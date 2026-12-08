//! The studio's model: a distributed application as the page edits it
//! (hosts on a grid, services and their versions, instances, the calls
//! between services, clients), written as an X_eTaL program over the
//! System library (`sy:`), which checks and runs it. Nothing is
//! computed here but the editing: the problems and the numbers come
//! back from X_eTaL's own engine (xetal-play) as printed.

use std::fmt::Write as _;

/// The grid's size: rows and columns of host cells.
pub const ROWS: u32 = 3;
pub const COLUMNS: u32 = 3;

/// The problems, by code (System's sy:DownHost to sy:BadEntry).
pub const PROBLEMS: [&str; 6] = [
    "instance on a down host",
    "service with no instance up",
    "service on a dependency cycle",
    "service calls more than one other (only chains run, for now)",
    "host over capacity",
    "client enters a service with no instance up",
];

#[derive(Clone, PartialEq, Debug)]
pub struct Host {
    pub name: String,
    /// Its cell, from 1.
    pub row: u32,
    pub column: u32,
    pub capacity: u32,
    pub up: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Version {
    /// The service, an index into `services`.
    pub service: usize,
    pub version: u32,
    /// Least latency and at most this much more, in ms.
    pub base: u32,
    pub spread: u32,
    /// Its share among the service's versions.
    pub weight: u32,
    /// Its code: the body of `{ x -> ... }`, over a batch of inputs.
    pub code: String,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Instance {
    pub service: usize,
    pub version: u32,
    /// An index into `hosts`.
    pub host: usize,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Connection {
    pub from: usize,
    pub to: usize,
    pub timeout: u32,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Client {
    pub name: String,
    pub entry: usize,
    /// Transactions a window.
    pub rate: u32,
    /// Each transaction's deadline at the entry, in ms.
    pub deadline: u32,
}

/// A distributed application, as the page edits it.
#[derive(Clone, PartialEq, Debug)]
pub struct System {
    pub hosts: Vec<Host>,
    pub services: Vec<String>,
    pub versions: Vec<Version>,
    pub instances: Vec<Instance>,
    pub connections: Vec<Connection>,
    pub clients: Vec<Client>,
}

fn version(service: usize, version: u32, base: u32, spread: u32, weight: u32, code: &str) -> Version {
    Version { service, version, base, spread, weight, code: code.into() }
}

impl System {
    /// The starting description, System's sy:e_xample: the proof of
    /// concept's A -> B -> C, B in two versions (v2 at weight 0), five
    /// instances on three hosts, one client.
    pub fn example() -> System {
        let host = |name: &str, row, column, capacity| Host { name: name.into(), row, column, capacity, up: true };
        let inst = |service, version, host| Instance { service, version, host };
        System {
            hosts: vec![host("host-1", 1, 1, 4), host("host-2", 1, 2, 4), host("host-3", 2, 1, 2)],
            services: vec!["A".into(), "B".into(), "C".into()],
            versions: vec![
                version(0, 1, 10, 10, 100, "x * x"),
                version(1, 1, 30, 30, 100, "x + 1"),
                version(1, 2, 25, 30, 0, "x + 1"),
                version(2, 1, 20, 20, 100, "x * x <= 100"),
            ],
            instances: vec![inst(0, 1, 0), inst(1, 1, 1), inst(1, 1, 1), inst(1, 2, 0), inst(2, 1, 2)],
            connections: vec![Connection { from: 0, to: 1, timeout: 200 }, Connection { from: 1, to: 2, timeout: 200 }],
            clients: vec![Client { name: "web".into(), entry: 0, rate: 20, deadline: 200 }],
        }
    }

    /// The host in a cell, if any.
    pub fn host_at(&self, row: u32, column: u32) -> Option<usize> {
        self.hosts.iter().position(|h| h.row == row && h.column == column)
    }

    /// A new host in an empty cell; its index.
    pub fn add_host(&mut self, row: u32, column: u32) -> Option<usize> {
        if self.host_at(row, column).is_some() || row == 0 || column == 0 || row > ROWS || column > COLUMNS {
            return None;
        }
        let n = (1..).find(|k| !self.hosts.iter().any(|h| h.name == format!("host-{k}"))).unwrap_or(1);
        self.hosts.push(Host { name: format!("host-{n}"), row, column, capacity: 4, up: true });
        Some(self.hosts.len() - 1)
    }

    /// Remove a host and the instances on it.
    pub fn remove_host(&mut self, h: usize) {
        if h >= self.hosts.len() {
            return;
        }
        self.instances.retain(|i| i.host != h);
        for i in &mut self.instances {
            if i.host > h {
                i.host -= 1;
            }
        }
        self.hosts.remove(h);
    }

    /// A new service, its first version answering its input unchanged;
    /// its index.
    pub fn add_service(&mut self) -> usize {
        let name = (b'A'..=b'Z').map(|c| (c as char).to_string()).find(|n| !self.services.contains(n)).unwrap_or_else(|| format!("S{}", self.services.len() + 1));
        self.services.push(name);
        let s = self.services.len() - 1;
        self.versions.push(version(s, 1, 10, 10, 100, "x"));
        s
    }

    /// A new version of a service, a copy of its latest, at weight 0;
    /// its number.
    pub fn add_version(&mut self, s: usize) -> Option<u32> {
        let last = self.versions.iter().filter(|v| v.service == s).max_by_key(|v| v.version)?.clone();
        let n = last.version + 1;
        self.versions.push(Version { version: n, weight: 0, ..last });
        Some(n)
    }

    /// The version rows of a service, in version order.
    pub fn versions_of(&self, s: usize) -> Vec<usize> {
        let mut v: Vec<usize> = (0..self.versions.len()).filter(|&r| self.versions[r].service == s).collect();
        v.sort_by_key(|&r| self.versions[r].version);
        v
    }

    /// Place an instance of a service's version on a host; its index.
    pub fn place(&mut self, service: usize, version: u32, host: usize) -> usize {
        self.instances.push(Instance { service, version, host });
        self.instances.len() - 1
    }

    pub fn move_instance(&mut self, i: usize, host: usize) {
        if let Some(x) = self.instances.get_mut(i) {
            x.host = host;
        }
    }

    pub fn remove_instance(&mut self, i: usize) {
        if i < self.instances.len() {
            self.instances.remove(i);
        }
    }

    /// Service `from` calls service `to` (once; 200 ms timeout).
    pub fn connect(&mut self, from: usize, to: usize) {
        if !self.connections.iter().any(|c| c.from == from && c.to == to) {
            self.connections.push(Connection { from, to, timeout: 200 });
        }
    }

    pub fn disconnect(&mut self, k: usize) {
        if k < self.connections.len() {
            self.connections.remove(k);
        }
    }

    /// The instances on a host.
    pub fn on_host(&self, h: usize) -> Vec<usize> {
        (0..self.instances.len()).filter(|&i| self.instances[i].host == h).collect()
    }

    /// An instance's label: "B v2".
    pub fn label(&self, i: usize) -> String {
        let x = &self.instances[i];
        format!("{} v{}", self.services[x.service], x.version)
    }

    /// What a problem names, in words.
    pub fn problem_text(&self, code: u32, item: u32) -> String {
        let what = PROBLEMS.get(code.wrapping_sub(1) as usize).copied().unwrap_or("problem");
        let k = item as usize;
        let who = match code {
            1 if k >= 1 && k <= self.instances.len() => {
                let x = &self.instances[k - 1];
                format!("{} on {}", self.label(k - 1), self.hosts[x.host].name)
            }
            2..=4 if k >= 1 && k <= self.services.len() => self.services[k - 1].clone(),
            5 if k >= 1 && k <= self.hosts.len() => self.hosts[k - 1].name.clone(),
            6 if k >= 1 && k <= self.clients.len() => self.clients[k - 1].name.clone(),
            _ => item.to_string(),
        };
        format!("{what}: {who}")
    }

    /// The description as X_eTaL: the five tables and the code.
    pub fn description(&self) -> String {
        let mut s = String::new();
        let table = |s: &mut String, name: &str, cols: usize, rows: Vec<Vec<u32>>, note: &str| {
            let _ = writeln!(s, "# {note}");
            if rows.is_empty() {
                let _ = writeln!(s, "{name} := 0 {cols} r_eshape 0");
            } else {
                let cells: Vec<String> = rows.iter().map(|r| r.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" ")).collect();
                let _ = writeln!(s, "{name} := {} {cols} r_eshape {}", rows.len(), cells.join("  "));
            }
        };
        s.push_str("\"sy:\" u_se< \"System\"\n");
        let names: Vec<String> = self.hosts.iter().map(|h| h.name.clone()).collect();
        table(&mut s, "hosts", 4, self.hosts.iter().map(|h| vec![h.row, h.column, h.capacity, h.up as u32]).collect(), &format!("hosts ({}): row, column, capacity, up", names.join(", ")));
        let services: Vec<String> = self.services.iter().enumerate().map(|(i, n)| format!("{} {n}", i + 1)).collect();
        table(&mut s, "versions", 5, self.versions.iter().map(|v| vec![v.service as u32 + 1, v.version, v.base, v.spread, v.weight]).collect(), &format!("versions (services {}): service, version, latency base, spread, weight", services.join(", ")));
        table(&mut s, "instances", 3, self.instances.iter().map(|i| vec![i.service as u32 + 1, i.version, i.host as u32 + 1]).collect(), "instances: service, version, host");
        table(&mut s, "connections", 3, self.connections.iter().map(|c| vec![c.from as u32 + 1, c.to as u32 + 1, c.timeout]).collect(), "connections: from, to, timeout (ms)");
        let clients: Vec<String> = self.clients.iter().map(|c| c.name.clone()).collect();
        table(&mut s, "clients", 3, self.clients.iter().map(|c| vec![c.entry as u32 + 1, c.rate, c.deadline]).collect(), &format!("clients ({}): entry, rate (a window), deadline (ms)", clients.join(", ")));
        s.push_str("s := (hosts, versions, instances, connections, clients)\n# each version's code, over a batch of inputs (a row per transaction)\n");
        for (r, v) in self.versions.iter().enumerate() {
            let _ = writeln!(s, "u:c_ode{} := {{ x -> {} }}  # {} v{}", r + 1, v.code.trim(), self.services.get(v.service).map_or("?", |n| n.as_str()), v.version);
        }
        let boxes: Vec<String> = (1..=self.versions.len()).map(|r| format!("e_nclose 'u:c_ode{r}")).collect();
        match boxes.len() {
            0 => s.push_str("codes := 0 r_eshape 0\n"),
            1 => {
                let _ = writeln!(s, "codes := {}", boxes[0]);
            }
            _ => {
                let (last, rest) = boxes.split_last().expect("two or more");
                let head: Vec<String> = rest.iter().map(|b| format!("({b})")).collect();
                let _ = writeln!(s, "codes := {} c_at {last}", head.join(" c_at "));
            }
        }
        s
    }

    /// The program that checks the description: its problems, a count
    /// then a row each (code, item).
    pub fn check_program(&self) -> String {
        format!("{}# the checks\np := sy:p_roblems s\n\"problems \" c_at f_ormat t_ally p\np\n", self.description())
    }

    /// The program that runs it for some windows from a seed.
    pub fn run_program(&self, windows: u32, seed: u32) -> String {
        format!(
            "{}# a run: {windows} windows of the workload\n(st, cl) := (s, codes, {seed}) sy:r_un {windows}\n\"instances \" c_at f_ormat t_ally st\nst\n\"clients \" c_at f_ormat t_ally cl\ncl\n",
            self.description()
        )
    }
}

/// The rows printed after a "NAME k" line: k rows of numbers.
fn rows(out: &str, name: &str) -> Option<Vec<Vec<i64>>> {
    let mut lines = out.lines();
    let k: usize = lines.by_ref().find_map(|l| l.strip_prefix(&format!("{name} ")))?.trim().parse().ok()?;
    let v: Vec<Vec<i64>> = lines.filter(|l| !l.trim().is_empty()).take(k).map(|l| l.split_whitespace().filter_map(|w| w.parse().ok()).collect()).collect();
    (v.len() == k).then_some(v)
}

/// The problems of a description, as (code, item), from X_eTaL (the
/// site's store must be installed: `store::install`).
pub fn check(s: &System) -> Result<Vec<(u32, u32)>, String> {
    let run = xetal_play::run(&s.check_program(), 1);
    if !run.err.is_empty() {
        return Err(run.err);
    }
    let v = rows(&run.out, "problems").ok_or("no problems line in the output")?;
    Ok(v.into_iter().filter(|r| r.len() == 2).map(|r| (r[0] as u32, r[1] as u32)).collect())
}

/// A run's numbers: per instance (requests, ok, timeouts, latency
/// summed) and per client (requests, ok, timeouts, failures, latency
/// summed, the sum of its ok outputs).
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Run {
    pub instances: Vec<[i64; 4]>,
    pub clients: Vec<[i64; 6]>,
}

fn fixed<const N: usize>(v: Vec<Vec<i64>>) -> Vec<[i64; N]> {
    v.into_iter().map(|r| std::array::from_fn(|i| r.get(i).copied().unwrap_or(0))).collect()
}

/// Run a description for some windows, from X_eTaL.
pub fn run(s: &System, windows: u32, seed: u32) -> Result<Run, String> {
    let run = xetal_play::run(&s.run_program(windows, seed), 1);
    if !run.err.is_empty() {
        return Err(run.err);
    }
    let instances = if s.instances.is_empty() { Vec::new() } else { fixed(rows(&run.out, "instances").ok_or("no instances line in the output")?) };
    let clients = fixed(rows(&run.out, "clients").ok_or("no clients line in the output")?);
    Ok(Run { instances, clients })
}
