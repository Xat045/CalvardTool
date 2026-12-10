#![cfg_attr(windows, windows_subsystem = "windows")]
//! CalvardTool: decompiles and builds the files of The Legend of Heroes: Trails through Daybreak, Daybreak II, Trails beyond the Horizon.
//!
//! CalvardTool — декомпиляция и сборка файлов The Legend of Heroes: Trails through Daybreak, Daybreak II, Trails beyond the Horizon.

#[allow(unused_imports)]
use calvard_tool::{leprintln, lformat, lprintln};
#[allow(unused_imports)]
use calvard_tool::lang::tr;

use calvard_tool::calvard::jobs::{self, Options};
use std::path::PathBuf;

#[allow(unused_macros)]
macro_rules! trf {
	($ru:literal, $en:literal $(, $a:expr)* $(,)?) => {
		if crate::gui_common::ui_en() { format!($en $(, $a)*) } else { format!($ru $(, $a)*) }
	};
}
mod cli_common;
mod gui_common;
mod calvard_gui;
mod calvard_pick;

struct Console;
fn say(a: std::fmt::Arguments) {
	use std::io::Write;
	let _ = writeln!(std::io::stdout(), "{a}");
}

impl calvard_tool::calvard::jobs::Sink for Console {
	fn log(&self, s: &str) { say(format_args!("{s}")) }
	fn progress(&self, d: usize, t: usize) { say(format_args!("@всего {d}/{t}")) }
	fn kind_done(&self, kind: &str) {
		if !kind.is_empty() {
			say(format_args!("@вид {kind}"))
		}
	}
	fn plan(&self, key: &str, shown: &str, files: usize) {
		say(format_args!("@папка {files}\t{key}\t{shown}"))
	}
	fn part_done(&self, key: &str) {
		say(format_args!("@файл {key}"))
	}
}

const USAGE: &str = "\
CalvardTool: decompiles and builds Trails through Daybreak / Daybreak II / Trails beyond the Horizon

Without parameters, the program window opens.

  CalvardTool decompile --game <game folder or .p3a file> --proj <project folder> [--title daybreak|daybreak2|horizon]
  CalvardTool compile   --game <game folder> --proj <..> --out <..> [--name MOD] [--rebuild] [--no-mods]
  CalvardTool extract   --game <..> --proj <..> --mask chr0000*   files from the archives as they are
  CalvardTool file <file> [--title ..]   one .dat/.tbl/.dds/.fnt/.json/.xlsx/.png there and back
  CalvardTool roundtrip <folder> [--title ..]   decompile and build every .dat/.tbl, compare
  CalvardTool pack <folder> <output.p3a>   build an archive from a folder
  CalvardTool ttf <font_us.fnt | font_us.json> --ttf <font.ttf|.otf> --atlas <font_us.png> [--chars ru|all|<letters>]
             letters from a .ttf (FontCreator) at the game font size: <name>_ttf.fnt + <name>_ttf.json and atlas <atlas>_ttf.png
             (for the game and the book editor); --chars ru (default): Russian letters and « » — – … №
  (--name: mod name, --rebuild: rebuild the game archives, --no-mods: without the mods folder)

";

fn usage() -> String {
	format!("{USAGE}{}", cli_common::COMMON_USAGE)
}

fn main() {
	calvard_tool::crash::install("CalvardTool", env!("VER_CALVARDTOOL"));
	let args: Vec<String> = std::env::args().skip(1).collect();
	if args.is_empty() && (cfg!(windows) || std::env::var("KISEKI_GUI").is_ok()) {
		calvard_gui::run();
		return;
	}
	#[cfg(windows)]
	{
		unsafe {
			windows_sys::Win32::System::Console::AttachConsole(windows_sys::Win32::System::Console::ATTACH_PARENT_PROCESS);
		}
	}
	let mut o = Options {
		game_dir: PathBuf::new(),
		sources: Vec::new(),
		rebuild: false,
		proj_dir: PathBuf::new(),
		out_dir: PathBuf::new(),
		mod_name: "KAI_MOD".into(),
		use_mods: true,
		scena: true,
		tables: true,
		textures: true,
		tex_dds: false,
		tables_json: false,
		check: true,
		other: false,
		keep_failed: true,
		mask: String::new(),
		only_changed: false,
		overwrite_edited: false,
		game: None,
		include: None,
		build_only: None,
	};
	match args.first().map(|s| s.as_str()) {
		Some("png2dds") if args.len() == 4 => {
			let r = (|| -> Result<(), String> {
				let png = std::fs::read(&args[1]).map_err(|e| e.to_string())?;
				let orig = std::fs::read(&args[2]).map_err(|e| e.to_string())?;
				let (d, _) = calvard_tool::calvard::dds::compile(&png, &orig)?;
				std::fs::write(&args[3], d).map_err(|e| e.to_string())
			})();
			if let Err(e) = r { eprintln!("{e}"); std::process::exit(1) }
			return;
		}
		Some("ttf") => std::process::exit(ttf_font(&args)),
		Some("roundtrip") if args.len() >= 2 => {
			if let Some(g) = cli_common::title_arg(&args).and_then(calvard_tool::calvard::game::Game::from_key) { calvard_tool::calvard::game::set(g) }
			fn walk(d: &std::path::Path, out: &mut Vec<PathBuf>) {
				if let Ok(rd) = std::fs::read_dir(d) { for e in rd.flatten() { let p = e.path(); if p.is_dir() { walk(&p, out) } else { out.push(p) } } }
			}
			if !std::path::Path::new(&args[1]).is_dir() {
				leprintln!("нет папки {}", "no folder {}", args[1]);
				std::process::exit(2);
			}
			let mut v = Vec::new();
			walk(std::path::Path::new(&args[1]), &mut v);
			v.sort();
			let (mut same, mut diff, mut fail, mut notext) = (0, 0, 0, 0);
			for f in &v {
				let d = match std::fs::read(f) {
					Ok(d) => d,
					Err(e) => { fail += 1; println!("FAIL {}: {e}", f.display()); continue }
				};
				let ext = f.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
				let r: Result<Option<Vec<u8>>, String> = match ext.as_str() {
					"dat" => calvard_tool::calvard::scena::decompile(&d).and_then(|(j, _)| calvard_tool::calvard::scena::compile(&j).map(Some)),
					"tbl" => calvard_tool::calvard::tbl::decompile(&d, &f.file_name().unwrap().to_string_lossy()).and_then(|(b, n, _)| if n == 0 { Ok(None) } else { calvard_tool::calvard::tbl::compile(&b, &d).map(Some) }),
					"fnt" => calvard_tool::calvard::fnt::decompile(&d).and_then(|j| calvard_tool::calvard::fnt::compile(j.as_bytes()).map(Some)),
					_ => continue,
				};
				match r {
					Ok(None) => notext += 1,
					Ok(Some(o)) if o == d => same += 1,
					Ok(Some(o)) => { diff += 1; lprintln!("DIFF {} ({} -> {} байт)", "DIFF {} ({} -> {} bytes)", f.display(), d.len(), o.len()); if std::env::var("RT_OUT").is_ok() { let _ = std::fs::write(f.with_extension("rt"), &o); } }
					Err(e) => { fail += 1; println!("FAIL {}: {}", f.display(), e.lines().next().unwrap_or("")) }
				}
			}
			if same + diff + fail + notext == 0 {
				lprintln!("в папке нет файлов, которые эта программа проверяет — проверено 0", "the folder has no files this program checks: 0 checked");
				std::process::exit(2);
			}
			lprintln!("одинаково {same}, отличается {diff}, ошибок {fail}, без текста {notext}", "same {same}, different {diff}, errors {fail}, no text {notext}");
			std::process::exit(if diff + fail > 0 { 1 } else { 0 });
		}
		Some("file") if args.len() >= 2 => {
			if let Some(g) = cli_common::title_arg(&args).and_then(calvard_tool::calvard::game::Game::from_key) {
				calvard_tool::calvard::game::set(g)
			}
			let f = PathBuf::from(&args[1]);
			let name = f.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
			let orig = |ext: &str| std::fs::read(f.with_extension(ext)).map_err(|e| lformat!("нужен оригинал {} рядом: {e}", "the original {} is needed next to it: {e}", f.with_extension(ext).display()));
			let r = (|| -> Result<(PathBuf, Vec<u8>), String> {
				let d = std::fs::read(&f).map_err(|e| e.to_string())?;
				if name.ends_with(".fnt") {
					Ok((f.with_extension("json"), calvard_tool::calvard::fnt::decompile(&d)?.into_bytes()))
				} else if name.ends_with(".json") && calvard_tool::calvard::fnt::looks_like(&String::from_utf8_lossy(&d)) {
					Ok((f.with_extension("fnt"), calvard_tool::calvard::fnt::compile(&d)?))
				} else if name.ends_with(".dat") {
					Ok((f.with_extension("json"), calvard_tool::calvard::scena::decompile(&d)?.0.into_bytes()))
				} else if name.ends_with(".tbl") {
					Ok((f.with_extension("xlsx"), calvard_tool::calvard::tbl::decompile(&d, &name)?.0))
				} else if name.ends_with(".dds") {
					Ok((f.with_extension("png"), calvard_tool::calvard::dds::decompile(&d)?.png))
				} else if name.ends_with(".json") {
					Ok((f.with_extension("dat"), calvard_tool::calvard::scena::compile(&String::from_utf8_lossy(&d))?))
				} else if name.ends_with(".xlsx") {
					Ok((f.with_extension("tbl"), calvard_tool::calvard::tbl::compile_checked(&d, &orig("tbl")?)?.0))
				} else if name.ends_with(".png") {
					Ok((f.with_extension("dds"), calvard_tool::calvard::dds::compile(&d, &orig("dds")?)?.0))
				} else {
					Err(tr("неизвестный тип файла: нужен .dat, .tbl, .dds, .fnt, .json, .xlsx или .png", "unknown file type: expected .dat, .tbl, .dds, .fnt, .json, .xlsx or .png").into())
				}
			})();
			match r.and_then(|(p, d)| {
				let p = if p.exists() && (name.ends_with(".xlsx") || name.ends_with(".png") || name.ends_with(".json") || name.ends_with(".fnt")) {
					p.with_file_name(format!("{}_new.{}", p.file_stem().unwrap_or_default().to_string_lossy(), p.extension().unwrap_or_default().to_string_lossy()))
				} else {
					p
				};
				std::fs::write(&p, d).map(|_| p).map_err(|e| e.to_string())
			}) {
				Ok(p) => println!("{}", p.display()),
				Err(e) => {
					leprintln!("ошибка: {e}", "error: {e}");
					std::process::exit(1);
				}
			}
			return;
		}
		Some("pack") if args.len() == 3 => {
			fn walk(d: &std::path::Path, out: &mut Vec<PathBuf>) {
				if let Ok(rd) = std::fs::read_dir(d) { for e in rd.flatten() { let p = e.path(); if p.is_dir() { walk(&p, out) } else { out.push(p) } } }
			}
			let root = PathBuf::from(&args[1]);
			let mut v = Vec::new();
			walk(&root, &mut v);
			let mut files: Vec<(String, Vec<u8>)> = Vec::new();
			for p in &v {
				match std::fs::read(p) {
					Ok(d) => files.push((p.strip_prefix(&root).unwrap_or(p).to_string_lossy().replace('\\', "/"), d)),
					Err(e) => { eprintln!("{}: {e}", p.display()); std::process::exit(1) }
				}
			}
			files.sort_by(|a, b| a.0.cmp(&b.0));
			if let Err(e) = std::fs::write(&args[2], calvard_tool::calvard::p3a::write(&files)) {
				eprintln!("{}: {e}", args[2]);
				std::process::exit(1);
			}
			lprintln!("{} файлов", "{} files", files.len());
			return;
		}
		_ => {}
	}
	let Some(cmd) = args.first().cloned() else {
		println!("{}", usage());
		return;
	};
	let a = match cli_common::parse(&args, &["--name"], &["--rebuild", "--no-mods"]) {
		Ok(a) => a,
		Err(e) => {
			eprintln!("{e}\n\n{}", usage());
			std::process::exit(2)
		}
	};
	if a.game.is_file() {
		o.sources.push(a.game.clone());
		o.game_dir = a.game.parent().map(|p| p.to_path_buf()).unwrap_or_default();
	} else {
		o.game_dir = a.game.clone();
	}
	o.proj_dir = a.proj.clone();
	o.out_dir = a.out.clone();
	o.rebuild = a.extra_flag("--rebuild");
	o.use_mods = !a.extra_flag("--no-mods");
	if let Some(n) = a.extra_val("--name") {
		o.mod_name = n.to_string();
	}
	o.mask = a.mask.clone();
	(o.scena, o.tables, o.textures, o.other) = (a.has_type("scena"), a.has_type("table"), a.has_type("texture"), a.has_type("other"));
	o.only_changed = a.changed.unwrap_or(true);
	o.keep_failed = a.keep_failed.unwrap_or(true);
	o.overwrite_edited = a.overwrite;
	o.tex_dds = a.dds;
	o.tables_json = a.tables_json;
	o.check = !a.no_check;
	if let Some(v) = &a.title {
		o.game = calvard_tool::calvard::game::Game::from_key(v);
		if o.game.is_none() {
			leprintln!("неизвестная игра {v}: daybreak, daybreak2, horizon", "unknown game {v}: daybreak, daybreak2, horizon");
			std::process::exit(2)
		}
	}
	if let Some(only) = &a.only.as_ref().map(|v| v.iter().map(|k| k.to_lowercase()).collect::<Vec<_>>()) {
		if cmd == "compile" {
			o.build_only = Some(only.iter().map(|k| if k.ends_with('/') { k.clone() } else { format!("{k}/") }).collect());
		} else {
			o.include = Some(only.clone());
		}
	}
	if cmd == "decompile" && let Some(on) = a.sections {
		cli_common::apply_sections(&o.proj_dir, &jobs::SECTIONS, on);
	}
	let s = match cmd.as_str() {
		"decompile" => jobs::decompile(&o, &Console),
		"compile" => jobs::compile(&o, &Console),
		"extract" => jobs::extract(&o, &Console),
		_ => { leprintln!("неизвестная команда {cmd}\n\n{}", "unknown command {cmd}\n\n{}", usage()); std::process::exit(2) }
	};
	std::process::exit(if s.failed > 0 { 1 } else { 0 });
}

fn ttf_font(args: &[String]) -> i32 {
	let a = match cli_common::parse(args, &["--ttf", "--chars", "--atlas"], &[]) {
		Ok(a) => a,
		Err(e) => {
			eprintln!("{e}\n\n{}", usage());
			return 2;
		}
	};
	let (Some(f), Some(ttf), Some(atlas)) = (a.free.first().map(PathBuf::from), a.extra_val("--ttf"), a.extra_val("--atlas")) else {
		leprintln!("нужны шрифт (font_us.fnt или font_us.json), --ttf <файл> и --atlas <font_us.png>\n\n{}", "a font (font_us.fnt or font_us.json), --ttf <file> and --atlas <font_us.png> are needed\n\n{}", usage());
		return 2;
	};
	match calvard_tool::calvard::fnt::ttf_files(&f, std::path::Path::new(atlas), std::path::Path::new(ttf), a.extra_val("--chars").unwrap_or("ru")) {
		Ok((out, png, n)) => {
			lprintln!("букв из .ttf: {n} -> {} (+ .fnt), атлас {}", "letters from .ttf: {n} -> {} (+ .fnt), atlas {}", out.display(), png.display());
			0
		}
		Err(e) => {
			eprintln!("{}: {e}", f.display());
			1
		}
	}
}
