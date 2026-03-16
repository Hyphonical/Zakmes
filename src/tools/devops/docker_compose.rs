use leptos::prelude::*;

use crate::components::*;
use crate::hooks::use_tool_state;
use crate::registry::*;

// ── Metadata ───────────────────────────────────────────

pub static META: ToolMeta = ToolMeta {
	id: "docker-compose",
	name: "Docker ↔ Compose",
	description: "Convert between docker run commands and Docker Compose YAML",
	icon: icondata::OcTerminalSm,
	category: Category::DevOps,
	keywords: &[
		"docker",
		"compose",
		"container",
		"run",
		"yaml",
		"composerize",
		"decomposerize",
		"devops",
	],
	connectivity: Connectivity::Offline,
};

// ── Shell tokenizer ────────────────────────────────────

/// Join backslash-newline continuations into single spaces.
fn normalize_continuations(input: &str) -> String {
	let mut out = String::with_capacity(input.len());
	let mut chars = input.chars().peekable();
	while let Some(ch) = chars.next() {
		if ch == '\\' {
			match chars.peek() {
				Some('\n') => {
					chars.next();
					out.push(' ');
				}
				Some('\r') => {
					chars.next();
					if chars.peek() == Some(&'\n') {
						chars.next();
					}
					out.push(' ');
				}
				_ => out.push(ch),
			}
		} else {
			out.push(ch);
		}
	}
	out
}

/// Split a shell command into tokens, respecting quotes and escapes.
fn tokenize(input: &str) -> Vec<String> {
	let mut tokens = Vec::new();
	let mut cur = String::new();
	let mut in_sq = false; // single-quoted
	let mut in_dq = false; // double-quoted
	let mut esc = false;

	for ch in input.chars() {
		if esc {
			cur.push(ch);
			esc = false;
			continue;
		}
		match ch {
			'\\' if !in_sq => esc = true,
			'\'' if !in_dq => in_sq = !in_sq,
			'"' if !in_sq => in_dq = !in_dq,
			c if c.is_ascii_whitespace() && !in_sq && !in_dq => {
				if !cur.is_empty() {
					tokens.push(std::mem::take(&mut cur));
				}
			}
			c => cur.push(c),
		}
	}
	if !cur.is_empty() {
		tokens.push(cur);
	}
	tokens
}

// ── Data structure ─────────────────────────────────────

type Tokens = std::iter::Peekable<std::vec::IntoIter<String>>;

#[derive(Default)]
pub struct DockerRunConfig {
	// Core
	pub image: String,
	pub command: Vec<String>,
	// Identity
	pub name: Option<String>,
	pub hostname: Option<String>,
	pub platform: Option<String>,
	// Networking
	pub network: Option<String>,
	pub ports: Vec<String>,
	pub expose: Vec<String>,
	pub dns: Vec<String>,
	pub extra_hosts: Vec<String>,
	pub links: Vec<String>,
	// Storage
	pub volumes: Vec<String>,
	pub mounts: Vec<String>,
	pub tmpfs: Vec<String>,
	// Environment
	pub environment: Vec<String>,
	pub env_files: Vec<String>,
	pub labels: Vec<String>,
	// Runtime
	pub restart: Option<String>,
	pub user: Option<String>,
	pub working_dir: Option<String>,
	pub entrypoint: Option<String>,
	pub stop_signal: Option<String>,
	pub shm_size: Option<String>,
	pub pid: Option<String>,
	pub ipc: Option<String>,
	pub runtime: Option<String>,
	pub pull_policy: Option<String>,
	pub log_driver: Option<String>,
	pub log_opts: Vec<String>,
	pub memory: Option<String>,
	pub cpus: Option<String>,
	pub gpus: Option<String>,
	// Security
	pub cap_add: Vec<String>,
	pub cap_drop: Vec<String>,
	pub security_opt: Vec<String>,
	pub sysctls: Vec<String>,
	pub devices: Vec<String>,
	// Boolean flags
	pub detach: bool,
	pub interactive: bool,
	pub tty: bool,
	pub privileged: bool,
	pub init: bool,
	pub read_only: bool,
	pub remove: bool,
}

// ── Composerize: docker run → Compose YAML ─────────────

/// Top-level composerize function.
pub fn run_to_compose(input: &str) -> Result<String, String> {
	let input = input.trim();
	if input.is_empty() {
		return Ok(String::new());
	}
	let normalized = normalize_continuations(input);
	let mut config = parse_run(&normalized)?;
	resolve_mounts(&mut config);
	Ok(emit_compose(&config))
}

fn parse_run(input: &str) -> Result<DockerRunConfig, String> {
	let tokens = tokenize(input);
	let mut it = tokens.into_iter().peekable();
	let mut cfg = DockerRunConfig::default();

	// Skip prefix: [sudo] docker [container] run|create
	if it.peek().map(|s| s.as_str()) == Some("sudo") {
		it.next();
	}
	if it.peek().map(|s| s.as_str()) == Some("docker") {
		it.next();
	}
	if it.peek().map(|s| s.as_str()) == Some("container") {
		it.next();
	}
	if matches!(it.peek().map(|s| s.as_str()), Some("run") | Some("create")) {
		it.next();
	}

	while let Some(tok) = it.next() {
		if tok == "--" {
			cfg.command.extend(it);
			break;
		}
		if tok.starts_with("--") {
			parse_long(&tok, &mut it, &mut cfg)?;
		} else if tok.starts_with('-') && tok.len() > 1 {
			parse_short(&tok, &mut it, &mut cfg)?;
		} else {
			// First positional = image, rest = command
			cfg.image = tok;
			cfg.command.extend(it);
			break;
		}
	}

	if cfg.image.is_empty() {
		return Err("No image found. Expected: docker run [OPTIONS] IMAGE [COMMAND]".into());
	}
	Ok(cfg)
}

fn parse_long(tok: &str, it: &mut Tokens, c: &mut DockerRunConfig) -> Result<(), String> {
	let raw = &tok[2..]; // strip "--"
	let (key, inl) = match raw.find('=') {
		Some(p) => (&raw[..p], Some(raw[p + 1..].to_string())),
		None => (raw, None),
	};

	// Boolean flags (no value)
	match key {
		"detach" => {
			c.detach = true;
			return Ok(());
		}
		"interactive" => {
			c.interactive = true;
			return Ok(());
		}
		"tty" => {
			c.tty = true;
			return Ok(());
		}
		"privileged" => {
			c.privileged = true;
			return Ok(());
		}
		"init" => {
			c.init = true;
			return Ok(());
		}
		"read-only" => {
			c.read_only = true;
			return Ok(());
		}
		"rm" => {
			c.remove = true;
			return Ok(());
		}
		_ => {}
	}

	// Value flags
	let v = inl
		.or_else(|| it.next())
		.ok_or_else(|| format!("--{key} requires a value"))?;

	match key {
		// Single-value
		"name" => c.name = Some(v),
		"hostname" => c.hostname = Some(v),
		"restart" => c.restart = Some(v),
		"network" | "net" => c.network = Some(v),
		"workdir" => c.working_dir = Some(v),
		"user" => c.user = Some(v),
		"entrypoint" => c.entrypoint = Some(v),
		"shm-size" => c.shm_size = Some(v),
		"stop-signal" => c.stop_signal = Some(v),
		"pid" => c.pid = Some(v),
		"ipc" => c.ipc = Some(v),
		"runtime" => c.runtime = Some(v),
		"pull" => c.pull_policy = Some(v),
		"platform" => c.platform = Some(v),
		"log-driver" => c.log_driver = Some(v),
		"memory" => c.memory = Some(v),
		"cpus" => c.cpus = Some(v),
		"gpus" => c.gpus = Some(v),
		// Multi-value
		"publish" => c.ports.push(v),
		"volume" => c.volumes.push(v),
		"env" => c.environment.push(v),
		"env-file" => c.env_files.push(v),
		"label" => c.labels.push(v),
		"cap-add" => c.cap_add.push(v),
		"cap-drop" => c.cap_drop.push(v),
		"device" => c.devices.push(v),
		"dns" => c.dns.push(v),
		"add-host" => c.extra_hosts.push(v),
		"tmpfs" => c.tmpfs.push(v),
		"security-opt" => c.security_opt.push(v),
		"sysctl" => c.sysctls.push(v),
		"log-opt" => c.log_opts.push(v),
		"mount" => c.mounts.push(v),
		"expose" => c.expose.push(v),
		"link" => c.links.push(v),
		_ => {} // Unknown flags are silently ignored
	}
	Ok(())
}

fn parse_short(tok: &str, it: &mut Tokens, c: &mut DockerRunConfig) -> Result<(), String> {
	let chars: Vec<char> = tok[1..].chars().collect();
	for (i, &ch) in chars.iter().enumerate() {
		match ch {
			// Boolean short flags (combinable: -dit)
			'd' => c.detach = true,
			'i' => c.interactive = true,
			't' => c.tty = true,

			// Value short flags
			'p' | 'v' | 'e' | 'u' | 'w' | 'l' | 'm' | 'h' => {
				let val = if i + 1 < chars.len() {
					// Remaining chars are the value: -eFOO=bar
					chars[i + 1..].iter().collect()
				} else {
					// Next token is the value: -e FOO=bar
					it.next().ok_or_else(|| format!("-{ch} requires a value"))?
				};
				match ch {
					'p' => c.ports.push(val),
					'v' => c.volumes.push(val),
					'e' => c.environment.push(val),
					'u' => c.user = Some(val),
					'w' => c.working_dir = Some(val),
					'l' => c.labels.push(val),
					'm' => c.memory = Some(val),
					'h' => c.hostname = Some(val),
					_ => unreachable!(),
				}
				break; // Value flag consumes the rest
			}
			_ => {} // Unknown short flag, skip
		}
	}
	Ok(())
}

/// Convert --mount key=value flags into volumes/tmpfs entries.
fn resolve_mounts(cfg: &mut DockerRunConfig) {
	let mounts = std::mem::take(&mut cfg.mounts);
	for m in &mounts {
		let mut mtype = "volume";
		let mut source = "";
		let mut target = "";
		let mut ro = false;

		for part in m.split(',') {
			let part = part.trim();
			if let Some((k, v)) = part.split_once('=') {
				match k.trim() {
					"type" => mtype = v.trim(),
					"source" | "src" => source = v.trim(),
					"target" | "destination" | "dst" => target = v.trim(),
					_ => {}
				}
			} else {
				let p = part.to_lowercase();
				if p == "readonly" || p == "ro" {
					ro = true;
				}
			}
		}

		if target.is_empty() {
			continue;
		}

		if mtype == "tmpfs" {
			cfg.tmpfs.push(target.to_string());
		} else {
			let mut vol = if source.is_empty() {
				target.to_string()
			} else {
				format!("{source}:{target}")
			};
			if ro {
				vol.push_str(":ro");
			}
			cfg.volumes.push(vol);
		}
	}
}

// ── Compose YAML emitter ───────────────────────────────

fn emit_compose(cfg: &DockerRunConfig) -> String {
	let svc = cfg
		.name
		.as_deref()
		.map(sanitize_svc_name)
		.unwrap_or_else(|| image_to_svc(&cfg.image));

	let mut l = Vec::<String>::new();

	// Macros for repetitive patterns
	macro_rules! opt {
		($key:expr, $val:expr) => {
			if let Some(ref v) = $val {
				l.push(format!("    {}: {}", $key, yq(v)));
			}
		};
	}
	macro_rules! list {
		($key:expr, $items:expr) => {
			if !$items.is_empty() {
				l.push(format!("    {}:", $key));
				for item in &$items {
					l.push(format!("      - {}", yq(item)));
				}
			}
		};
	}

	l.push("services:".into());
	l.push(format!("  {svc}:"));
	l.push(format!("    image: {}", cfg.image));

	opt!("container_name", cfg.name);
	opt!("hostname", cfg.hostname);
	opt!("entrypoint", cfg.entrypoint);

	// Command
	if !cfg.command.is_empty() {
		if cfg.command.len() == 1 {
			l.push(format!("    command: {}", yq(&cfg.command[0])));
		} else {
			l.push("    command:".into());
			for c in &cfg.command {
				l.push(format!("      - {}", yq(c)));
			}
		}
	}

	opt!("restart", cfg.restart);

	// Network: special modes vs named networks
	if let Some(ref net) = cfg.network {
		if is_special_network(net) {
			l.push(format!("    network_mode: {}", yq(net)));
		} else {
			l.push("    networks:".into());
			l.push(format!("      - {}", yq(net)));
		}
	}

	list!("ports", cfg.ports);
	list!("expose", cfg.expose);
	list!("volumes", cfg.volumes);
	list!("environment", cfg.environment);
	list!("env_file", cfg.env_files);

	// Labels: emit as map if all entries are KEY=VALUE
	if !cfg.labels.is_empty() {
		if cfg.labels.iter().all(|l| l.contains('=')) {
			l.push("    labels:".into());
			for label in &cfg.labels {
				if let Some((k, v)) = label.split_once('=') {
					l.push(format!("      {}: {}", k, yq(v)));
				}
			}
		} else {
			list!("labels", cfg.labels);
		}
	}

	opt!("user", cfg.user);
	opt!("working_dir", cfg.working_dir);

	// Boolean flags (only emit when true)
	if cfg.privileged {
		l.push("    privileged: true".into());
	}
	if cfg.init {
		l.push("    init: true".into());
	}
	if cfg.read_only {
		l.push("    read_only: true".into());
	}
	if cfg.tty {
		l.push("    tty: true".into());
	}
	if cfg.interactive {
		l.push("    stdin_open: true".into());
	}

	list!("cap_add", cfg.cap_add);
	list!("cap_drop", cfg.cap_drop);
	list!("devices", cfg.devices);
	list!("tmpfs", cfg.tmpfs);
	list!("dns", cfg.dns);
	list!("extra_hosts", cfg.extra_hosts);
	list!("security_opt", cfg.security_opt);

	// Sysctls: emit as map if all KEY=VALUE
	if !cfg.sysctls.is_empty() {
		if cfg.sysctls.iter().all(|s| s.contains('=')) {
			l.push("    sysctls:".into());
			for s in &cfg.sysctls {
				if let Some((k, v)) = s.split_once('=') {
					l.push(format!("      {}: {}", k, yq(v)));
				}
			}
		} else {
			list!("sysctls", cfg.sysctls);
		}
	}

	opt!("shm_size", cfg.shm_size);
	opt!("pid", cfg.pid);
	opt!("ipc", cfg.ipc);
	opt!("stop_signal", cfg.stop_signal);

	// Logging
	if cfg.log_driver.is_some() || !cfg.log_opts.is_empty() {
		l.push("    logging:".into());
		if let Some(ref d) = cfg.log_driver {
			l.push(format!("      driver: {}", yq(d)));
		}
		if !cfg.log_opts.is_empty() {
			l.push("      options:".into());
			for opt in &cfg.log_opts {
				if let Some((k, v)) = opt.split_once('=') {
					l.push(format!("        {}: {}", k, yq(v)));
				}
			}
		}
	}

	opt!("platform", cfg.platform);
	opt!("runtime", cfg.runtime);

	// Deploy resources (memory, cpus, gpus)
	let has_resources = cfg.memory.is_some() || cfg.cpus.is_some() || cfg.gpus.is_some();
	if has_resources {
		l.push("    deploy:".into());
		l.push("      resources:".into());
		if cfg.memory.is_some() || cfg.cpus.is_some() {
			l.push("        limits:".into());
			if let Some(ref m) = cfg.memory {
				l.push(format!("          memory: {}", yq(m)));
			}
			if let Some(ref c) = cfg.cpus {
				l.push(format!("          cpus: {}", yq(c)));
			}
		}
		if let Some(ref g) = cfg.gpus {
			l.push("        reservations:".into());
			l.push("          devices:".into());
			l.push("            - driver: nvidia".into());
			let count = if g == "all" { "all" } else { g.as_str() };
			l.push(format!("              count: {count}"));
			l.push("              capabilities: [gpu]".into());
		}
	}

	list!("links", cfg.links);

	l.join("\n")
}

// ── Decomposerize: Compose YAML → docker run ──────────

/// Top-level decomposerize function.
pub fn compose_to_run(yaml: &str) -> Result<String, String> {
	if yaml.trim().is_empty() {
		return Ok(String::new());
	}

	let doc: serde_json::Value =
		serde_yml::from_str(yaml).map_err(|e| format!("Invalid YAML: {e}"))?;

	let services = doc
		.get("services")
		.and_then(|v| v.as_object())
		.ok_or("No 'services' key found in the YAML.")?;

	if services.is_empty() {
		return Err("No services defined.".into());
	}

	let multi = services.len() > 1;
	let mut out = Vec::new();
	for (name, svc) in services {
		let cmd = svc_to_run(name, svc)?;
		if multi {
			out.push(format!("# {name}\n{cmd}"));
		} else {
			out.push(cmd);
		}
	}
	Ok(out.join("\n\n"))
}

fn svc_to_run(name: &str, s: &serde_json::Value) -> Result<String, String> {
	let image = s.get("image").and_then(|v| v.as_str()).ok_or_else(|| {
		format!(
			"Service '{name}' has no 'image' field. \
				 (Build-only services can't be converted to docker run.)"
		)
	})?;

	let mut f: Vec<String> = Vec::new();

	// Compose services run detached by convention
	f.push("-d".into());

	// Container name
	let cn = s
		.get("container_name")
		.and_then(|v| v.as_str())
		.unwrap_or(name);
	f.push(format!("--name {}", sq(cn)));

	// Simple string options
	for &(ck, flag) in &[
		("hostname", "--hostname"),
		("working_dir", "--workdir"),
		("user", "--user"),
		("entrypoint", "--entrypoint"),
		("restart", "--restart"),
		("shm_size", "--shm-size"),
		("stop_signal", "--stop-signal"),
		("pid", "--pid"),
		("ipc", "--ipc"),
		("runtime", "--runtime"),
		("platform", "--platform"),
		("pull_policy", "--pull"),
	] {
		if let Some(v) = s.get(ck).and_then(|v| v.as_str()) {
			f.push(format!("{flag} {}", sq(v)));
		}
	}

	// Network
	if let Some(nm) = s.get("network_mode").and_then(|v| v.as_str()) {
		f.push(format!("--network {}", sq(nm)));
	} else if let Some(nets) = s.get("networks") {
		let first = nets
			.as_array()
			.and_then(|a| a.first())
			.and_then(|v| v.as_str())
			.or_else(|| {
				nets.as_object()
					.and_then(|o| o.keys().next().map(|s| s.as_str()))
			});
		if let Some(net) = first {
			f.push(format!("--network {}", sq(net)));
		}
	}

	// Ports (short + long syntax)
	for p in extract_ports(s) {
		f.push(format!("-p {}", sq(&p)));
	}

	// Expose
	for e in extract_str_list(s, "expose") {
		f.push(format!("--expose {}", sq(&e)));
	}

	// Volumes (short + long syntax)
	for v in extract_volumes(s) {
		f.push(format!("-v {}", sq(&v)));
	}

	// Tmpfs
	for t in extract_str_list(s, "tmpfs") {
		f.push(format!("--tmpfs {}", sq(&t)));
	}

	// Environment (list or map format)
	if let Some(env) = s.get("environment") {
		if let Some(arr) = env.as_array() {
			for e in arr {
				if let Some(sv) = e.as_str() {
					f.push(format!("-e {}", sq(sv)));
				}
			}
		} else if let Some(obj) = env.as_object() {
			for (k, v) in obj {
				let val = scalar_to_string(v);
				f.push(format!("-e {}", sq(&format!("{k}={val}"))));
			}
		}
	}

	// Env file
	if let Some(ef) = s.get("env_file") {
		for path in str_or_list(ef) {
			f.push(format!("--env-file {}", sq(&path)));
		}
	}

	// Labels (list or map format)
	if let Some(labels) = s.get("labels") {
		if let Some(arr) = labels.as_array() {
			for l in arr {
				if let Some(sv) = l.as_str() {
					f.push(format!("-l {}", sq(sv)));
				}
			}
		} else if let Some(obj) = labels.as_object() {
			for (k, v) in obj {
				let val = scalar_to_string(v);
				f.push(format!("-l {}", sq(&format!("{k}={val}"))));
			}
		}
	}

	// Boolean flags
	if s.get("privileged").and_then(|v| v.as_bool()) == Some(true) {
		f.push("--privileged".into());
	}
	if s.get("init").and_then(|v| v.as_bool()) == Some(true) {
		f.push("--init".into());
	}
	if s.get("read_only").and_then(|v| v.as_bool()) == Some(true) {
		f.push("--read-only".into());
	}
	if s.get("tty").and_then(|v| v.as_bool()) == Some(true) {
		f.push("-t".into());
	}
	if s.get("stdin_open").and_then(|v| v.as_bool()) == Some(true) {
		f.push("-i".into());
	}

	// List-type flags
	for &(ck, flag) in &[
		("cap_add", "--cap-add"),
		("cap_drop", "--cap-drop"),
		("devices", "--device"),
		("dns", "--dns"),
		("extra_hosts", "--add-host"),
		("security_opt", "--security-opt"),
		("links", "--link"),
	] {
		for item in extract_str_list(s, ck) {
			f.push(format!("{flag} {}", sq(&item)));
		}
	}

	// Sysctls (map or list)
	if let Some(sc) = s.get("sysctls") {
		if let Some(obj) = sc.as_object() {
			for (k, v) in obj {
				f.push(format!("--sysctl {}={}", k, scalar_to_string(v)));
			}
		} else if let Some(arr) = sc.as_array() {
			for item in arr {
				if let Some(sv) = item.as_str() {
					f.push(format!("--sysctl {sv}"));
				}
			}
		}
	}

	// Logging
	if let Some(log) = s.get("logging") {
		if let Some(d) = log.get("driver").and_then(|v| v.as_str()) {
			f.push(format!("--log-driver {}", sq(d)));
		}
		if let Some(opts) = log.get("options").and_then(|v| v.as_object()) {
			for (k, v) in opts {
				f.push(format!("--log-opt {}={}", k, scalar_to_string(v)));
			}
		}
	}

	// Deploy resources
	if let Some(deploy) = s.get("deploy")
		&& let Some(res) = deploy.get("resources")
		&& let Some(limits) = res.get("limits")
	{
		if let Some(mem) = limits.get("memory").and_then(|v| v.as_str()) {
			f.push(format!("--memory {}", sq(mem)));
		}
		if let Some(cpus) = limits.get("cpus") {
			f.push(format!("--cpus {}", scalar_to_string(cpus)));
		}
	}

	// Build final command: docker run [flags] IMAGE [command]
	let mut parts = vec!["docker run".to_string()];
	parts.extend(f);
	parts.push(image.to_string());

	// Command
	if let Some(cmd) = s.get("command") {
		if let Some(sv) = cmd.as_str() {
			parts.push(sv.to_string());
		} else if let Some(arr) = cmd.as_array() {
			for c in arr {
				if let Some(sv) = c.as_str() {
					parts.push(sq(sv));
				}
			}
		}
	}

	Ok(fmt_run(&parts))
}

// ── Shared helpers ─────────────────────────────────────

fn is_special_network(n: &str) -> bool {
	matches!(n, "host" | "bridge" | "none")
		|| n.starts_with("service:")
		|| n.starts_with("container:")
}

fn image_to_svc(image: &str) -> String {
	image
		.split('/')
		.next_back()
		.unwrap_or(image)
		.split(':')
		.next()
		.unwrap_or(image)
		.to_string()
}

fn sanitize_svc_name(name: &str) -> String {
	name.chars()
		.map(|c| {
			if c.is_alphanumeric() || c == '-' || c == '_' {
				c
			} else {
				'-'
			}
		})
		.collect::<String>()
		.to_lowercase()
}

/// Quote a string for safe YAML output.
fn yq(s: &str) -> String {
	if s.is_empty() {
		return r#""""#.to_string();
	}
	let needs_quotes =
		s.contains(':')
			|| s.contains('#')
			|| s.contains('{')
			|| s.contains('}')
			|| s.contains('[')
			|| s.contains(']')
			|| s.contains(',')
			|| s.contains('&')
			|| s.contains('*')
			|| s.contains('!')
			|| s.contains('|')
			|| s.contains('>')
			|| s.contains('\'')
			|| s.contains('"')
			|| s.contains('%')
			|| s.contains('@')
			|| s.contains('`')
			|| s.contains(' ')
			|| s.starts_with('-')
			|| s.starts_with('?')
			|| matches!(
				s,
				"true"
					| "false" | "yes"
					| "no" | "null" | "~"
					| "True" | "False"
					| "Yes" | "No" | "Null"
					| "TRUE" | "FALSE"
					| "YES" | "NO" | "NULL"
					| "on" | "off" | "On"
					| "Off" | "ON" | "OFF"
			);
	if needs_quotes {
		format!(r#""{}""#, s.replace('\\', r#"\\"#).replace('"', r#"\""#))
	} else {
		s.to_string()
	}
}

/// Quote a string for safe shell output.
fn sq(s: &str) -> String {
	if s.is_empty() {
		return "''".into();
	}
	if s.chars()
		.all(|c| c.is_alphanumeric() || "-_./:%+=@,^".contains(c))
	{
		s.to_string()
	} else {
		format!("'{}'", s.replace('\'', "'\\''"))
	}
}

/// Format a docker run command with `\` line continuations.
fn fmt_run(parts: &[String]) -> String {
	if parts.len() <= 3 {
		return parts.join(" ");
	}
	let mut lines = vec![parts[0].clone()];
	for p in &parts[1..] {
		lines.push(format!("  {p}"));
	}
	let last = lines.len() - 1;
	lines
		.iter()
		.enumerate()
		.map(|(i, line)| {
			if i < last {
				format!("{line} \\")
			} else {
				line.clone()
			}
		})
		.collect::<Vec<_>>()
		.join("\n")
}

fn scalar_to_string(v: &serde_json::Value) -> String {
	match v {
		serde_json::Value::String(s) => s.clone(),
		serde_json::Value::Number(n) => n.to_string(),
		serde_json::Value::Bool(b) => b.to_string(),
		serde_json::Value::Null => String::new(),
		other => other.to_string(),
	}
}

fn str_or_list(v: &serde_json::Value) -> Vec<String> {
	if let Some(s) = v.as_str() {
		return vec![s.to_string()];
	}
	if let Some(arr) = v.as_array() {
		return arr
			.iter()
			.filter_map(|i| i.as_str().map(String::from))
			.collect();
	}
	Vec::new()
}

fn extract_str_list(svc: &serde_json::Value, key: &str) -> Vec<String> {
	svc.get(key)
		.and_then(|v| v.as_array())
		.map(|arr| arr.iter().map(scalar_to_string).collect())
		.unwrap_or_default()
}

/// Extract volumes, handling both short string syntax and long object syntax.
fn extract_volumes(svc: &serde_json::Value) -> Vec<String> {
	let Some(arr) = svc.get("volumes").and_then(|v| v.as_array()) else {
		return Vec::new();
	};
	let mut vols = Vec::new();
	for item in arr {
		if let Some(s) = item.as_str() {
			vols.push(s.to_string());
		} else if let Some(obj) = item.as_object() {
			let src = obj.get("source").and_then(|v| v.as_str()).unwrap_or("");
			let tgt = obj.get("target").and_then(|v| v.as_str()).unwrap_or("");
			let ro = obj
				.get("read_only")
				.and_then(|v| v.as_bool())
				.unwrap_or(false);
			if tgt.is_empty() {
				continue;
			}
			let mut vol = if src.is_empty() {
				tgt.to_string()
			} else {
				format!("{src}:{tgt}")
			};
			if ro {
				vol.push_str(":ro");
			}
			vols.push(vol);
		}
	}
	vols
}

/// Extract ports, handling short strings, bare numbers, and long object syntax.
fn extract_ports(svc: &serde_json::Value) -> Vec<String> {
	let Some(arr) = svc.get("ports").and_then(|v| v.as_array()) else {
		return Vec::new();
	};
	let mut ports = Vec::new();
	for item in arr {
		if let Some(s) = item.as_str() {
			ports.push(s.to_string());
		} else if let Some(n) = item.as_u64() {
			ports.push(format!("{n}:{n}"));
		} else if let Some(obj) = item.as_object() {
			let target = obj.get("target").and_then(|v| v.as_u64()).unwrap_or(0);
			let published = obj
				.get("published")
				.and_then(|v| {
					v.as_u64()
						.or_else(|| v.as_str().and_then(|s| s.parse().ok()))
				})
				.unwrap_or(target);
			let proto = obj.get("protocol").and_then(|v| v.as_str());
			let mut p = format!("{published}:{target}");
			if let Some(pr) = proto {
				p.push('/');
				p.push_str(pr);
			}
			ports.push(p);
		}
	}
	ports
}

// ── UI Component ───────────────────────────────────────

const MODE_OPTIONS: &[(&str, &str)] = &[
	("composerize", "Composerize"),
	("decomposerize", "Decomposerize"),
];

#[component]
pub fn DockerCompose() -> impl IntoView {
	let (input, set_input) = signal(String::new());
	let (mode, set_mode) = use_tool_state("docker_mode", "composerize".to_string());

	let output = Memo::new(move |_| {
		let text = input.get();
		if text.trim().is_empty() {
			return String::new();
		}
		let result = if mode.get() == "decomposerize" {
			compose_to_run(&text)
		} else {
			run_to_compose(&text)
		};
		match result {
			Ok(s) => s,
			Err(e) => e,
		}
	});
	let output_signal = Signal::from(output);

	view! {
		<ToolLayout meta=&META>
			<div class="flex flex-col gap-4">
				<SegmentedControl
					options=MODE_OPTIONS.to_vec()
					value=mode
					set_value=set_mode
				/>
				<div class="grid grid-cols-1 lg:grid-cols-2 gap-4">
					<InputPanel
						label="Input"
						placeholder="Paste a docker run command or docker-compose.yml..."
						value=input
						set_value=set_input
					/>
					<OutputPanel label="Output" value=output_signal>
						<CopyButton value=output_signal />
					</OutputPanel>
				</div>
			</div>
		</ToolLayout>
	}
}
