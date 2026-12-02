//! Icons in the Compare text: <I…> codes are drawn with pictures from the game's textures.
//!
//! * <I0>…<I440> are cells of the game's icon texture icons.png (a 21×21 grid of 48-pixel cells): items,
//!   statuses, "!" markers, PlayStation buttons. They are shown as they are.
//! * <I900> and up are "actions" (open the menu, search…). Which button an action uses is stored in the
//!   game's executable, so each number is assigned once to a gamepad button (by position: "bottom", "R3"…)
//!   and separately to a key. The picture comes from ph3_button_prompts.png (PC version, 128-pixel grid):
//!   five gamepad sets with the buttons in the same places, plus keyboard and mouse.
//!
//! Display only: nothing is written to the translation files.
//!
//! Значки в тексте Сверки: коды <I…> показываются картинками из текстур игры.
//!
//! * <I0>…<I440> — ячейки текстуры значков игры icons.png (сетка 21×21 по 48 точек): предметы,
//! статусы, «!»-точки, кнопки PlayStation из отладочной сцены. Показываются сами.
//! * <I900> и выше — «действия» (открыть меню, поиск осколков…). Какая это кнопка, записано в самой
//! программе игры, поэтому номер один раз назначается кнопкой геймпада (по месту: «нижняя», «R3»…)
//! и отдельно — клавишей. Значок берётся из ph3_button_prompts.png (PC-версия, сетка 128 точек):
//! там пять наборов геймпадов с кнопками на одних и тех же местах, клавиатура и мышь.
//!
//! Только для показа: в файлы перевода ничего не пишется.

#[allow(unused_imports)]
use calvard_tool::{leprintln, lformat, lprintln};
#[allow(unused_imports)]
use calvard_tool::lang::tr;
use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

/// Placeholder character for an <In> code in the text (Unicode private use area, never used in the game texts).
///
/// Символ-заместитель для кода <In> в тексте (частная область Unicode, в текстах игр не встречается).
pub const SENT0: u32 = 0xF0000;
/// Number of cells in the icons.png texture (21×21).
///
/// Номера ячеек текстуры icons.png (21×21).
pub const ATLAS_MAX: u32 = 441;

/// True if the code is an icon from the game texture (shown as is), not an action button.
///
/// Значок из текстуры игры (показывается сам), а не кнопка-действие.
pub fn is_atlas(n: u32) -> bool {
	n < ATLAS_MAX
}

/// How the code is written in the text: <I912>.
///
/// Как код записан в тексте: <I912>.
pub fn code_label(n: u32) -> String {
	format!("<I{n}>")
}

/// Device names.
///
/// Названия устройств.
pub fn devices() -> [&'static str; 6] {
	devices_list()
}

pub fn devices_list() -> [&'static str; 6] {
	["PlayStation", "Xbox", "Nintendo Switch", "Steam Deck", "Stadia", tr("Клавиатура", "Keyboard")]
}
/// First row of each set in ph3_button_prompts.png: PlayStation, Xbox, Switch, Steam Deck (with "•••"), Stadia.
///
/// Первая строка набора в ph3_button_prompts.png: PlayStation, Xbox, Switch, Steam Deck (с «•••»), Stadia.
const SET_ROW: [u32; 5] = [0, 4, 12, 16, 8];

pub fn pad_table() -> Vec<(&'static str, &'static str, u32, u32)> {
	vec![
	("south", tr("нижняя", "bottom"), 0, 0),
	("east", tr("правая", "right"), 1, 0),
	("west", tr("левая", "left"), 2, 0),
	("north", tr("верхняя", "top"), 3, 0),
	("L1", "L1", 0, 4),
	("R1", "R1", 0, 5),
	("L2", "L2", 1, 4),
	("R2", "R2", 1, 5),
	("L3", "L3", 1, 6),
	("R3", "R3", 3, 6),
	("LS", tr("левый стик", "left stick"), 0, 6),
	("RS", tr("правый стик", "right stick"), 2, 6),
	("up", tr("крест. ↑", "D-pad ↑"), 2, 1),
	("down", tr("крест. ↓", "D-pad ↓"), 3, 1),
	("left", tr("крест. ←", "D-pad ←"), 0, 1),
	("right", tr("крест. →", "D-pad →"), 1, 1),
	("dpadLR", tr("крест. ←→", "D-pad ←→"), 1, 2),
	("dpadUD", tr("крест. ↑↓", "D-pad ↑↓"), 2, 2),
	("dpad", tr("крестовина", "D-pad"), 3, 2),
	("view", "View / −", 3, 4),
	("menu", "Menu / +", 3, 5),
]
}

/// Keyboard and mouse: (key, row, column) in ph3_button_prompts.png.
///
/// Клавиши и мышь: (ключ, строка, столбец) в ph3_button_prompts.png.
pub fn keys() -> Vec<(String, u32, u32)> {
	let mut v = Vec::new();
	let mut row = |r: u32, c0: u32, names: &[&str]| {
		for (i, n) in names.iter().enumerate() {
			if !n.is_empty() {
				v.push((n.to_string(), r, c0 + i as u32));
			}
		}
	};
	row(0, 18, &["F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12"]);
	row(1, 18, &["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"]);
	row(2, 18, &["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"]);
	row(3, 18, &["A", "S", "D", "F", "G", "H", "J", "K", "L"]);
	row(4, 18, &["Z", "X", "C", "V", "B", "N", "M", "Space"]);
	row(5, 18, &["`", "-", "=", "[", "]", "\\", ";", "'", ",", ".", "/"]);
	row(6, 18, &["Shift", "Shift R", "Ctrl", "Ctrl R", "Alt", "Alt R", "Esc", "Enter", "Backspace", "Tab"]);
	row(7, 18, &["←", "→", "↑", "↓", "Ins", "Del", "Home", "End", "Page Up", "Page Down", "", tr("Стрелки", "Arrows")]);
	row(8, 18, &["Num 1", "Num 2", "Num 3", "Num 4", "Num 5", "Num 6", "Num 7", "Num 8", "Num 9", "Num 0"]);
	row(9, 18, &["Num +", "Num -", "Num *", "Num /", "Num Enter", "Num ."]);
	row(14, 18, &[tr("Мышь Л", "Mouse L"), tr("Мышь П", "Mouse R"), tr("Колесо", "Wheel"), tr("Мышь 4", "Mouse 4"), tr("Мышь 5", "Mouse 5"), tr("Колесо ↕", "Wheel ↕"), tr("Колесо ↑", "Wheel ↑"), tr("Колесо ↓", "Wheel ↓")]);
	v
}

/// Wide icons in icons.png that take two cells: L1, R1, touchpad, L2, R2…
///
/// Широкие значки в icons.png (две ячейки): L1, R1, тачпад, L2, R2…
fn atlas_width(n: u32) -> u32 {
	match n {
		214 | 216 | 218 | 220 | 222 | 235 | 237 | 256 | 258 => 2,
		_ => 1,
	}
}

/// Default button of an action code, taken from the game's layout files (misc/layout_pc_eng/*.lay): elements with
/// button_prompt_id are named after the PlayStation buttons (cross, circle, triangle, l1, L2_prev_button…).
///
/// Кнопка по умолчанию — из файлов раскладки игры и скриншотов PlayStation-управления (misc/layout_pc_eng/*.lay): элементы с button_prompt_id
/// названы там по кнопкам PlayStation консольной версии (cross, circle, triangle, l1, L2_prev_button…).
pub fn default_pad(n: u32) -> Option<&'static str> {
	Some(match n {
		900 | 1062 | 1126 => "south",
		901 | 1127 => "east",
		1010 | 1060 | 1124 => "north",
		1011 | 1061 | 1125 => "west",
		1016 => "L1",
		1017 | 1128 => "R1",
		1018 => "L2",
		1019 => "R2",
		1024 => "R3",
		1063 | 1121 => "right",
		1064 | 1123 | 1159 => "left",
		1065 | 1120 | 1052 => "up",
		1068 | 1122 => "down",
		1129 | 1050 | 1066 => "menu",
		912 => "R3",
		907 => "L1",
		1114 => "L2",
		1051 => "view",
		1054 => "left",
		1055 => "right",
		1040 => "LS",
		1041 => "RS",
		1049 => "RS",
		1995 => "L1+R1",
		1996 => "dpadUD",
		906 => "R1",
		902 => "south",
		903 => "east",
		904 => "west",
		905 => "R2",
		908 => "north",
		909 => "R1",
		914 => "R3",
		1020 => "menu",
		1021 => "view",
		1031 => "L2",
		1053 => "down",
		1072 => "R3",
		1113 => "north",
		910 => "L2+R2",
		_ => return None,
	})
}

/// What an action code does, from the game's help pictures (note_help*.png + prompts.json) and the menu layout.
///
/// Что делает код — из картинок справки игры (note_help*.png + prompts.json) и раскладки меню.
pub fn action_name(n: u32) -> Option<&'static str> {
	Some(match n {
		900 => tr("подтвердить / говорить / осмотреть", "confirm / talk / examine"),
		901 => tr("отмена", "cancel"),
		902 => tr("атака на поле", "field attack"),
		903 => tr("уворот", "dodge"),
		904 => tr("развернуть осколки", "expand shards"),
		905 => tr("заряженная атака", "charged attack"),
		906 => tr("рывок", "dash"),
		907 => tr("сменить лидера", "change leader"),
		908 => tr("открыть сундук", "open chest"),
		909 => tr("автопродвижение текста", "text auto-advance"),
		910 => tr("ускоренный режим (L2+R2)", "high-speed mode (L2+R2)"),
		912 => tr("поиск осколков", "shard search"),
		914 => tr("захват цели", "target lock"),
		1010 => tr("действие меню (△)", "menu action (△)"),
		1011 => tr("действие меню (□)", "menu action (□)"),
		1016 => tr("вкладка влево", "tab left"),
		1017 => tr("вкладка вправо", "tab right"),
		1018 => tr("страница назад", "page back"),
		1019 => tr("страница вперёд", "page forward"),
		1020 => tr("пропуск", "skip"),
		1021 => tr("особое действие меню", "special menu action"),
		1024 => tr("прокрутка", "scroll"),
		1031 => tr("скрыть окно текста", "hide the text window"),
		1040 => tr("движение", "movement"),
		1041 => tr("камера", "camera"),
		1049 => tr("управление камерой (карта)", "camera control (map)"),
		1050 => tr("главное меню", "main menu"),
		1051 => tr("блокнот", "notebook"),
		1052 => tr("журнал", "log"),
		1053 => tr("развернуть миникарту", "expand the minimap"),
		1054 => tr("список дел", "to-do list"),
		1055 => tr("меню путешествий", "travel menu"),
		1060 => tr("лагерь: предметы", "camp: items"),
		1061 => tr("лагерь: орбмент", "camp: orbment"),
		1062 => tr("лагерь: снаряжение", "camp: equipment"),
		1063 => tr("лагерь: статус", "camp: status"),
		1064 => tr("лагерь: тактика", "camp: tactics"),
		1065 => tr("лагерь: достижения", "camp: achievements"),
		1068 => tr("лагерь: изготовление", "camp: crafting"),
		1113 => tr("быстрое искусство", "quick arts"),
		1114 => tr("Shortcut — удерживать L2", "Shortcut: hold L2"),
		1120 => tr("L2 + ↑: достижения", "L2 + ↑: achievements"),
		1121 => tr("L2 + →: отряд", "L2 + →: party"),
		1122 => tr("L2 + ↓: справка", "L2 + ↓: help"),
		1123 => tr("L2 + ←: термины", "L2 + ←: glossary"),
		1124 => tr("L2 + △: предметы", "L2 + △: items"),
		1125 => tr("L2 + □: лечение", "L2 + □: healing"),
		1126 => tr("L2 + ×: рыбалка", "L2 + ×: fishing"),
		1127 => "L2 + ○",
		1128 => tr("L2 + R1: магазин дронов", "L2 + R1: drone shop"),
		1129 => tr("L2 + Options: система", "L2 + Options: system"),
		1066 => tr("системное меню", "system menu"),
		1072 => tr("сменить позу", "change pose"),
		1159 => tr("термины к месту", "contextual glossary"),
		1161..=1163 => tr("ускоренный режим", "high-speed mode"),
		_ => return None,
	})
}

pub struct Buttons {
	pub on: bool,
	pub device: usize,
	pub game_dir: String,
	/// code number -> gamepad button (a key from PAD)
	///
	/// номер -> кнопка геймпада (ключ из PAD)
	pub pad: BTreeMap<u32, String>,
	/// code number -> keyboard key
	///
	/// номер -> клавиша
	pub kb: BTreeMap<u32, String>,
	icons: Option<image::RgbaImage>,
	prompts: Option<image::RgbaImage>,

	/// ItemTableData record number (t_item.tbl) -> icons.png cell
	///
	/// Калвард: номер записи ItemTableData (t_item.tbl) -> ячейка icons.png
	pub kai_items: HashMap<u32, u32>,
	/// SkillParam record number (t_skill.tbl) -> craft icon (290 C, 292 support, 293 S)
	///
	/// Калвард: номер записи SkillParam (t_skill.tbl) -> значок ремесла (290 C, 292 поддержка, 293 S)
	pub kai_skills: HashMap<u32, u32>,
	/// codes {17}{ID} (item, 0) and {21}{ID} (craft, 1): (kind, ID) -> record number in the table
	///
	/// коды {17}{ID} (предмет, 0) и {21}{ID} (ремесло, 1): (вид, ID) -> номер записи в таблице
	pub kai_ids: HashMap<(u8, u32), u32>,
	/// SkillParam record number -> power icon (E…SS, X, XX) by the SkillPowerIcon table
	///
	/// Калвард: номер записи SkillParam -> значок силы (E…SS, X, XX) по таблице SkillPowerIcon
	pub kai_skill_rank: HashMap<u32, Vec<u32>>,
	pub kai_item_tail: HashMap<u32, Vec<u32>>,
	/// SkillRangeHelpData record number (t_itemhelp.tbl) -> area icon (294 One, 299 Self…)
	///
	/// Калвард: номер записи SkillRangeHelpData (t_itemhelp.tbl) -> значок дальности (294 One, 299 Self…)
	pub kai_ranges: HashMap<u32, u32>,
	/// icons of t_itemhelp rows by the key "Section#number.field" (effects, parameters, elements)
	///
	/// Калвард: значки строк t_itemhelp по ключу «Раздел#номер.поле» (эффекты, параметры, стихии)
	pub kai_help: HashMap<String, u32>,
	kai_items_from: Option<PathBuf>,
	loaded_from: String,
	cache: HashMap<String, Option<(TextureHandle, f32)>>,
	/// icon width / height (for its place in the line; computed without the graphics card)
	///
	/// ширина/высота значка (для места в строке; считается без видеокарты)
	aspects: std::cell::RefCell<HashMap<String, f32>>,
	nonempty: std::cell::RefCell<HashMap<String, bool>>,
	pub status: String,
}

/// File with the button assignments.
///
/// Назначения кнопок.
pub fn map_file() -> &'static str {
	"CalvardCompare_buttons.txt"
}

pub use calvard_tool::pack;

/// Built-in icon sets: the "Icons\<folder>" folder next to the program: (name, folder).
///
/// Калвард: встроенные наборы значков — папка «Значки\<папка>» рядом с программой: (название, папка).
pub const KAI_GAMES: [(&str, &str); 3] = [("Daybreak 1", "Daybreak-1"), ("Daybreak 2", "Daybreak-2"), ("Horizon", "Horizon")];

/// The "Icons" folder next to the program.
///
/// Папка «Значки» рядом с программой.
pub fn icons_root() -> PathBuf {
	crate::gui_common::exe_dir().join(tr("Значки", "Icons"))
}


impl Buttons {
	pub fn new(on: bool, device: usize, game_dir: String) -> Buttons {
		let mut b = Buttons { on, device: device.min(devices_list().len() - 1), game_dir, pad: BTreeMap::new(), kb: BTreeMap::new(), icons: None, prompts: None, kai_items: HashMap::new(), kai_skills: HashMap::new(), kai_ids: HashMap::new(), kai_skill_rank: HashMap::new(), kai_item_tail: HashMap::new(), kai_ranges: HashMap::new(), kai_help: HashMap::new(), kai_items_from: None, loaded_from: String::new(), cache: HashMap::new(), aspects: Default::default(), nonempty: Default::default(), status: String::new() };
		b.read_map();
		b
	}

	fn read_map(&mut self) {
		let (old, new) = (crate::gui_common::exe_dir().join("KaiCompare_buttons.txt"), crate::gui_common::exe_dir().join(map_file()));
		if old.is_file() && !new.is_file() && std::fs::rename(&old, &new).is_err() {
			let _ = std::fs::copy(&old, &new);
		}
		let Ok(s) = std::fs::read_to_string(new) else { return };
		for l in s.lines() {
			let l = l.trim();
			if l.starts_with('#') || l.is_empty() {
				continue;
			}
			let Some((a, b)) = l.split_once('=') else { continue };
			let (a, b) = (a.trim(), b.trim().to_string());
			if let Some(n) = a.strip_suffix("kb").map(str::trim).and_then(|x| x.parse::<u32>().ok()) {
				self.kb.insert(n, b);
			} else if let Ok(n) = a.parse::<u32>() {
				self.pad.insert(n, b);
			}
		}
	}

	pub fn save_map(&self) {
		let mut s = String::from(tr("# Сверка: какая кнопка у кодов <I900…> в тексте (только для показа в Сверке)\n# 912 = R3     — кнопка геймпада по месту (south/east/west/north, L1, R1, L2, R2, L3, R3, LS, RS, up/down/left/right, dpad, view, menu)\n# 912 kb = Q   — клавиша на клавиатуре\n", "# Compare: which button the <I900…> codes in the text use (only for display in Compare)\n# 912 = R3     - a gamepad button by position (south/east/west/north, L1, R1, L2, R2, L3, R3, LS, RS, up/down/left/right, dpad, view, menu)\n# 912 kb = Q   - a keyboard key\n"));
		for (n, k) in &self.pad {
			s.push_str(&format!("{n} = {k}\n"));
		}
		for (n, k) in &self.kb {
			s.push_str(&format!("{n} kb = {k}\n"));
		}
		let _ = std::fs::write(crate::gui_common::exe_dir().join(map_file()), s);
	}

	/// Loads the icons of the chosen set (from data.dat or the "Icons" folder) if they are not loaded yet.
	///
	/// Загрузить значки выбранного набора («data.dat» или папка «Значки»), если ещё не загружены.
	pub fn ensure_loaded(&mut self) {
		if !KAI_GAMES.iter().any(|g| g.1 == self.game_dir.trim()) {
			let l = self.game_dir.to_lowercase();
			self.game_dir = if ["daybreak-2", "daybreak 2", "daybreak ii", "daybreak2", "db2"].iter().any(|k| l.contains(k)) {
				"Daybreak-2"
			} else if l.contains("daybreak") || l.contains("db1") {
				"Daybreak-1"
			} else {
				"Horizon"
			}
			.into();
		}

		let dir = self.game_dir.trim().to_string();
		if dir == self.loaded_from {
			return;
		}
		self.loaded_from = dir.clone();
		self.cache.clear();
		self.aspects.borrow_mut().clear();
		self.nonempty.borrow_mut().clear();
		self.icons = None;
		self.prompts = None;
		let d = icons_root().join(&dir);
		let in_pack = pack::has_game(&dir);
		let missing = !in_pack && !d.is_dir();
		let no_icons = lformat!("Нет файла «{}» рядом с программой — распакуйте архив Сверки целиком.", "The file '{}' is not next to the program: unpack the whole CalvardCompare archive.", pack::FILE);

		let file = |name: &str| -> Option<image::RgbaImage> {
			let b = if in_pack { pack::get(name)? } else { std::fs::read(icons_root().join(name)).ok()? };
			image::load_from_memory(&b).ok().map(|i| i.to_rgba8())
		};
		self.icons = file(&format!("{dir}/icons.png"));
		self.prompts = file("ph3_button_prompts.png");
		let yes = |b: bool| if b { tr("найдена", "found") } else { tr("не найдена", "not found") };
		self.status = if missing {
			no_icons
		} else {
			lformat!("icons.png (предметы, статусы, «!») — {} · ph3_button_prompts.png (кнопки устройств) — {}", "icons.png (items, statuses, '!') {} · ph3_button_prompts.png (device buttons) {}", yes(self.icons.is_some()), yes(self.prompts.is_some()))
		};
	}
	/// Reads t_item.tbl (the first one found in the given places) if it is not read yet.
	///
	/// Калвард: прочитать t_item.tbl (первый найденный из списка мест), если ещё не прочитан.
	pub fn load_kai_items(&mut self, places: &[PathBuf]) {
		let gd = PathBuf::from(self.game_dir.trim());
		let mut all: Vec<PathBuf> = places.to_vec();
		all.push(gd.clone());
		for base in all {
			for rel in ["_original/table_eng/t_item.tbl", "table_eng/t_item.tbl", "_original/table_en/t_item.tbl", "table_en/t_item.tbl", "_original/table/t_item.tbl", "t_item.tbl"] {
				let p = base.join(rel);
				if p.is_file() {
					if self.kai_items_from.as_ref() == Some(&p) {
						return;
					}
					if let Ok(b) = std::fs::read(&p) {
						self.kai_items = parse_kai_t_item(&b);
						self.kai_ids = parse_tbl_ids(&b, "ItemTableData").into_iter().map(|(id, k)| ((0, id), k)).collect();
						self.kai_item_tail = parse_kai_item_tail(&b);
						if let Ok(sk) = std::fs::read(p.with_file_name("t_skill.tbl")) {
							self.kai_skills = parse_kai_t_skill(&sk);
							self.kai_ids.extend(parse_tbl_ids(&sk, "SkillParam").into_iter().map(|(id, k)| ((1, id), k)));
							self.kai_skill_rank = parse_kai_skill_rank(&sk);
						}
						if let Ok(ih) = std::fs::read(p.with_file_name("t_itemhelp.tbl")) {
							self.kai_ranges = parse_kai_section_icon(&ih, "SkillRangeHelpData", 16);
							self.kai_help.clear();
							let mut put = |sec: &str, at: usize, fields: &[&str]| {
								for (k, v) in parse_kai_section_icon(&ih, sec, at) {
									for f in fields {
										self.kai_help.entry(format!("{sec}#{k}.{f}")).or_insert(v);
									}
								}
							};
							put("SkillEffectHelpData", 68, &["text3"]);
							put("SkillEffectHelpData", 64, &["text1", "text2", "text3"]);
							put("SkillItemStatusData", 32, &["text1", "text2"]);
							put("AttrTypeHelpData", 16, &["element_name"]);
						}

						self.kai_items_from = Some(p);
						return;
					}
				}
			}
		}
	}

	/// Whether the code will be drawn as an icon (otherwise as a framed number).
	///
	/// Будет ли код нарисован значком (иначе — номер в рамке).
	pub fn drawable(&self, n: u32) -> bool {
		if is_atlas(n) {

			self.icons.is_some()
		} else if self.device == 5 {
			self.prompts.is_some() && self.kb_of(n).is_some()
		} else {
			self.prompts.is_some() && self.pad_of(n).is_some()
		}
	}

	/// Gamepad button of a code: the user's assignment or the one from the game files.
	///
	/// Кнопка геймпада кода: своя (назначенная) или из файлов игры.
	pub fn pad_of(&self, n: u32) -> Option<String> {
		self.pad.get(&n).cloned().or_else(|| default_pad(n).map(str::to_string))
	}

	/// Assigned by the user (not taken from the game files).
	///
	/// Назначено вручную (а не взято из файлов игры).
	pub fn is_custom(&self, n: u32) -> bool {
		if self.device == 5 { self.kb.contains_key(&n) } else { self.pad.contains_key(&n) }
	}

	/// Keyboard key assigned to a code.
	///
	/// Клавиша кода (назначенная).
	pub fn kb_of(&self, n: u32) -> Option<String> {
		self.kb.get(&n).cloned()
	}

	pub fn ready(&self) -> bool {
		self.icons.is_some() || self.prompts.is_some()
	}

	/// Texture of a key: 0 is the icons (icons.png), anything else is buttons and keys (ph3_button_prompts.png).
	///
	/// Какая текстура у ключа: 0 — значки (icons.png), остальное — кнопки и клавиши (ph3_button_prompts.png).
	fn src_img(&self, src: u8) -> Option<&image::RgbaImage> {
		if src == 0 { self.icons.as_ref() } else { self.prompts.as_ref() }
	}

	/// The assignment or the device changed: the icons must be rebuilt.
	///
	/// Сменили назначение или устройство — значки пересобрать.
	pub fn changed(&mut self) {
		self.cache.retain(|k, _| k.starts_with("i:"));
		self.aspects.borrow_mut().retain(|k, _| k.starts_with("i:"));
	}

	fn locate(&self, n: u32) -> Option<(String, Vec<(u32, u32, u32, u32)>, u8)> {
		if n < ATLAS_MAX {

			return Some((format!("i:{n}"), vec![((n % 21) * 48, (n / 21) * 48, 48 * atlas_width(n), 48)], 0));
		}
		let key = if self.device == 5 { format!("k:{}", self.kb_of(n)?) } else { format!("p:{}:{}", self.device, self.pad_of(n)?) };
		let rects = Self::cells_of(&key)?;
		Some((key.clone(), rects, Self::key_src(&key)))
	}

	fn key_src(key: &str) -> u8 {
		if key.starts_with("k:") { 2 } else { 1 }

	}

	/// Cells of all buttons of a key (for a combination, of each part).
	///
	/// Места всех кнопок ключа (для комбинаций — каждой части).
	fn cells_of(key: &str) -> Option<Vec<(u32, u32, u32, u32)>> {
		let (pre, body) = if let Some(b) = key.strip_prefix("k:") {
			("k:".to_string(), b)
		} else {
			let mut it = key.splitn(3, ':');
			let p = it.next()?;
			let d = it.next()?;
			(format!("{p}:{d}:"), it.next()?)
		};
		let mut v = Vec::new();
		for p in split_combo(body) {
			let (r, c) = Self::cell_pos(&format!("{pre}{p}"))?;
			v.push((c * 128, r * 128, 128, 128));
		}
		Some(v)
	}

	fn cell_pos(key: &str) -> Option<(u32, u32)> {
		if let Some(k) = key.strip_prefix("k:") {
			keys().into_iter().find(|x| x.0 == k).map(|x| (x.1, x.2))
		} else {
			let mut it = key.splitn(3, ':').skip(1);
			let dev: usize = it.next()?.parse().ok()?;
			let b = it.next()?;

			pad_table().iter().find(|x| x.0 == b).map(|x| (SET_ROW[dev.min(4)] + x.2, x.3))
		}
	}

	/// Width / height of the icon of code n (by the opaque part of the picture).
	///
	/// Ширина/высота значка кода n (по непрозрачной части картинки).
	pub fn aspect(&self, n: u32) -> f32 {
		let Some((key, rects, src)) = self.locate(n) else { return 1.0 };
		if let Some(a) = self.aspects.borrow().get(&key) {
			return *a;
		}
		let img = self.src_img(src);
		let a = img.and_then(|img| Self::compose(img, &rects)).map(|t| t.width() as f32 / t.height() as f32).unwrap_or(1.0);
		self.aspects.borrow_mut().insert(key, a);
		a
	}

	/// Cuts an icon out without its transparent margins.
	///
	/// Вырезать значок без прозрачных полей.
	fn trimmed(img: &image::RgbaImage, x: u32, y: u32, w: u32, h: u32) -> Option<image::RgbaImage> {
		if x + w > img.width() || y + h > img.height() {
			return None;
		}
		let sub = image::imageops::crop_imm(img, x, y, w, h).to_image();
		let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
		for (px, py, p) in sub.enumerate_pixels() {
			if p[3] > 8 {
				x0 = x0.min(px);
				y0 = y0.min(py);
				x1 = x1.max(px + 1);
				y1 = y1.max(py + 1);
			}
		}
		if x1 <= x0 || y1 <= y0 {
			return None;
		}
		Some(image::imageops::crop_imm(&sub, x0, y0, x1 - x0, y1 - y0).to_image())
	}

	/// One icon or a combination: the parts side by side with "+" between them.
	///
	/// Один значок или комбинация: части рядом, между ними «+».
	fn compose(img: &image::RgbaImage, rects: &[(u32, u32, u32, u32)]) -> Option<image::RgbaImage> {
		let parts: Vec<image::RgbaImage> = rects.iter().map(|&(x, y, w, h)| Self::trimmed(img, x, y, w, h)).collect::<Option<_>>()?;
		if parts.len() == 1 {
			return parts.into_iter().next();
		}
		let h = parts.iter().map(|p| p.height()).max()?;
		let plus = (h * 5 / 10).max(6);
		let gap = (h / 12).max(2);
		let w: u32 = parts.iter().map(|p| p.width()).sum::<u32>() + (parts.len() as u32 - 1) * (plus + 2 * gap);
		let mut out = image::RgbaImage::new(w, h);
		let mut x = 0;
		for (i, p) in parts.iter().enumerate() {
			if i > 0 {
				let cx = x + gap + plus / 2;
				let cy = h / 2;
				let t = (plus / 6).max(2);
				for yy in cy.saturating_sub(plus / 2)..(cy + plus / 2).min(h) {
					for xx in cx.saturating_sub(plus / 2)..(cx + plus / 2).min(w) {
						let on_v = xx + t / 2 >= cx && xx < cx + t - t / 2;
						let on_h = yy + t / 2 >= cy && yy < cy + t - t / 2;
						if on_v || on_h {
							out.put_pixel(xx, yy, image::Rgba([140, 140, 150, 255]));
						}
					}
				}
				x += plus + 2 * gap;
			}
			let dy = (h - p.height()) / 2;
			image::imageops::overlay(&mut out, p, x as i64, dy as i64);
			x += p.width();
		}
		Some(out)
	}

	fn upload_img(ctx: &egui::Context, name: &str, t: &image::RgbaImage) -> (TextureHandle, f32) {
		let ci = ColorImage::from_rgba_unmultiplied([t.width() as usize, t.height() as usize], t.as_raw());
		let tex = ctx.load_texture(name, ci, TextureOptions::LINEAR);
		(tex, t.width() as f32 / t.height() as f32)
	}

	/// Icon of code n on the chosen device: (texture, width / height). None if it is not found or not assigned.
	///
	/// Значок для кода n на выбранном устройстве: (текстура, ширина/высота). None — не найден или не назначен.
	pub fn icon(&mut self, ctx: &egui::Context, n: u32) -> Option<(TextureHandle, f32)> {
		let (key, rects, src) = self.locate(n)?;
		if let Some(v) = self.cache.get(&key) {
			return v.clone();
		}
		let img = self.src_img(src);
		let v = img.and_then(|img| Self::compose(img, &rects)).map(|t| Self::upload_img(ctx, &key, &t));
		self.cache.insert(key, v.clone());
		v
	}

	/// Icon of a button by its key "p:device:button" / "k:key" (for the palette in the assignment window).
	///
	/// Значок кнопки по ключу «p:устройство:кнопка» / «k:клавиша» (для палитры в окне назначения).
	pub fn cell(&mut self, ctx: &egui::Context, key: &str) -> Option<(TextureHandle, f32)> {
		if let Some(v) = self.cache.get(key) {
			return v.clone();
		}
		let img = self.src_img(Self::key_src(key))?;
		let v = Self::cells_of(key).and_then(|r| Self::compose(img, &r)).map(|t| Self::upload_img(ctx, key, &t));
		self.cache.insert(key.to_string(), v.clone());
		v
	}

	/// Assignment label: "R3", "Q" or nothing.
	///
	/// Подпись назначения: «R3», «Q» или пусто.
	pub fn label(&self, n: u32) -> Option<String> {
		if self.device == 5 {
			self.kb_of(n)
		} else {
			self.pad_of(n).map(|k| split_combo(&k).iter().map(|p| pad_table().iter().find(|x| x.0 == p).map(|x| x.1.to_string()).unwrap_or(p.clone())).collect::<Vec<_>>().join("+"))
		}
	}
}

/// Parts of a combination "L2+R2" / "Ctrl+Num +": a "+" at the end of a part (the Num + key) stays with it.
///
/// Части комбинации «L2+R2» / «Ctrl+Num +»: «+» в конце части (клавиша Num +) остаётся при ней.
pub fn split_combo(s: &str) -> Vec<String> {
	let mut v: Vec<String> = Vec::new();
	for seg in s.split('+') {
		if seg.trim().is_empty() {
			if let Some(last) = v.last_mut() {
				last.push('+');
			}
		} else {
			v.push(seg.trim().to_string());
		}
	}
	v.iter_mut().for_each(|x| {
		if x.ends_with('+') && !x.ends_with(" +") {
			x.insert(x.len() - 1, ' ');
		}
	});
	if v.is_empty() {
		v.push(s.to_string());
	}
	v
}

/// Replaces <In> codes with placeholder characters (before cleaning, so they are not cut out).
///
/// Заменить коды <In> на символы-заместители (до clean, чтобы они не вырезались).
pub fn mark_codes(s: &str) -> String {
	let mut out = String::with_capacity(s.len());
	let mut rest = s;
	while let Some(p) = rest.find("<I") {
		out.push_str(&rest[..p]);
		let after = &rest[p + 2..];
		let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
		if !digits.is_empty() && after[digits.len()..].starts_with('>')
			&& let Some(ch) = digits.parse::<u32>().ok().filter(|&n| n < 0xFFFF).and_then(|n| char::from_u32(SENT0 + n)) {
				out.push(ch);
				rest = &after[digits.len() + 1..];
				continue;
			}
		out.push_str("<I");
		rest = after;
	}
	out.push_str(rest);
	out
}

/// Whether the text has icon codes (a quick check before markup).
///
/// Есть ли в тексте коды значков (быстрая проверка перед разметкой).
pub fn has_codes(s: &str) -> bool {
	s.contains("<I")
}

/// t_item.tbl ("#TBL"), section ItemTableData: the icon number is at +26; for equipment (icon 0) it depends on the
/// kind: weapon is 22 + character number, then shield, armor, shoes, accessories…
///
/// Калвард: t_item.tbl («#TBL»), раздел ItemTableData: в записи номер значка (+26),
/// а у снаряжения (значок 0) — по виду: оружие — 22 + номер персонажа, щит, броня, обувь, аксессуары…
pub fn parse_kai_t_item(d: &[u8]) -> HashMap<u32, u32> {
	let mut m = HashMap::new();
	let u32at = |o: usize| d.get(o..o + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as usize);
	let u16at = |o: usize| d.get(o..o + 2).map(|x| u16::from_le_bytes([x[0], x[1]]) as u32);
	if d.get(0..4) != Some(b"#TBL") {
		return m;
	}
	let n = u32at(4).unwrap_or(0);
	for i in 0..n {
		let h = 8 + i * 80;
		let Some(name) = d.get(h..h + 64) else { break };
		let name = String::from_utf8_lossy(name.split(|&c| c == 0).next().unwrap_or(&[])).to_string();
		if name != "ItemTableData" {
			continue;
		}
		let (Some(off), Some(sz), Some(cnt)) = (u32at(h + 68), u32at(h + 72), u32at(h + 76)) else { break };
		if sz < 28 {
			break;
		}
		for k in 0..cnt {
			let r = off + k * sz;
			let (Some(chr), Some(cat), Some(icon)) = (u16at(r + 4), d.get(r + 24).copied(), u16at(r + 26)) else { break };
			let cell = if icon != 0 {
				icon
			} else {
				match cat {
					0 => match u16at(r) {
						Some(id @ 310..=317) => 112 + id - 310,
						_ => continue,
					},
					12 => match chr {
						0 => 22,
						1 => 23,
						9 => 34,
						149 => 41,
						2 => 24,
						3 => 25,
						4 => 27,
						5 => 29,
						6 => 26,
						8 => 40,
						10 => 28,
						11 => 30,
						12 => 33,
						17 => 36,
						18 => 37,
						19 => 35,
						20 => 53,
						21 => 54,
						22 => 55,
						23 => 56,
						24 => 57,
						62 => 32,
						63 => 31,
						151 => 38,
						152 => 39,
						159 => 58,
						_ => continue,
					},
					13 => 21,
					14 => 2,
					15 => 3,
					16 => 4,
					17 => 15,
					18 => 17,
					19 => 16,
					23 => match d.get(r + 30).copied() {
						Some(e @ 1..=7) => 41 + e as u32,
						_ => continue,
					},
					24 => 13,
					25 => 5,
					_ => continue,
				}
			};
			m.insert(k as u32, cell);
		}
	}
	m
}

/// Section of a #TBL table: record ID (u16 at the start) -> record number (ItemTableData#N in t_item.xlsx).
///
/// Раздел таблицы #TBL: ID записи (u16 в начале) -> номер записи (ItemTableData#N в t_item.xlsx).
pub fn parse_tbl_ids(d: &[u8], section: &str) -> HashMap<u32, u32> {
	let mut m = HashMap::new();
	let u32at = |o: usize| d.get(o..o + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as usize);
	if d.get(0..4) != Some(b"#TBL") {
		return m;
	}
	for i in 0..u32at(4).unwrap_or(0) {
		let h = 8 + i * 80;
		let Some(name) = d.get(h..h + 64) else { break };
		if name.split(|&c| c == 0).next() != Some(section.as_bytes()) {
			continue;
		}
		let (Some(off), Some(sz), Some(cnt)) = (u32at(h + 68), u32at(h + 72), u32at(h + 76)) else { break };
		for k in 0..cnt {
			let Some(x) = d.get(off + k * sz..off + k * sz + 2) else { break };
			m.entry(u16::from_le_bytes([x[0], x[1]]) as u32).or_insert(k as u32);
		}
	}
	m
}

/// t_skill.tbl, section SkillParam: type (+16) 2 is a craft, 3 an S-craft; "Z" in the flags (+8) is a support craft.
///
/// Калвард: t_skill.tbl, раздел SkillParam: тип (+16) 2 — ремесло, 3 — S-ремесло; в флагах (+8) «Z» — поддержка.
pub fn parse_kai_t_skill(d: &[u8]) -> HashMap<u32, u32> {
	let mut m = HashMap::new();
	let u32at = |o: usize| d.get(o..o + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as usize);
	if d.get(0..4) != Some(b"#TBL") {
		return m;
	}
	let n = u32at(4).unwrap_or(0);
	for i in 0..n {
		let h = 8 + i * 80;
		let Some(name) = d.get(h..h + 64) else { break };
		if name.split(|&c| c == 0).next() != Some(b"SkillParam".as_slice()) {
			continue;
		}
		let (Some(off), Some(sz), Some(cnt)) = (u32at(h + 68), u32at(h + 72), u32at(h + 76)) else { break };
		for k in 0..cnt {
			let r = off + k * sz;
			let Some(kind) = d.get(r + 16).copied() else { break };
			let flags: Vec<u8> = d.get(r + 8..r + 16).map(|x| u64::from_le_bytes(x.try_into().unwrap()) as usize).and_then(|p| d.get(p..)).map(|x| x.iter().take_while(|&&c| c != 0).copied().collect()).unwrap_or_default();
			let cell = match kind {
				3 => 293,
				2 if flags.contains(&b'Z') => 292,
				2 => 290,
				_ => continue,
			};
			m.insert(k as u32, cell);
		}
	}
	m
}

/// Icon stored in a #TBL section at offset `at` (u16): record number -> icon.
///
/// Калвард: значок, записанный в разделе таблицы #TBL по смещению `at` (u16): номер записи -> значок.
pub fn parse_kai_section_icon(d: &[u8], section: &str, at: usize) -> HashMap<u32, u32> {
	let mut m = HashMap::new();
	let u32at = |o: usize| d.get(o..o + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as usize);
	if d.get(0..4) != Some(b"#TBL") {
		return m;
	}
	for i in 0..u32at(4).unwrap_or(0) {
		let h = 8 + i * 80;
		let Some(name) = d.get(h..h + 64) else { break };
		if name.split(|&c| c == 0).next() != Some(section.as_bytes()) {
			continue;
		}
		let (Some(off), Some(sz), Some(cnt)) = (u32at(h + 68), u32at(h + 72), u32at(h + 76)) else { break };
		for k in 0..cnt {
			if let Some(v) = d.get(off + k * sz + at..off + k * sz + at + 2).map(|x| u16::from_le_bytes([x[0], x[1]]) as u32)
				&& v > 0 && v < ATLAS_MAX {
					m.insert(k as u32, v);
				}
		}
	}
	m
}


/// Icons at the end of a craft line, as in the Crafts menu: effect (+142), area (+32, target from the flags at +8),
/// power (+52) by the SkillPowerIcon thresholds (threshold, icon).
///
/// Калвард: значки в конце строки ремесла, как в меню «Crafts»: эффект (+142), радиус (+32 и цель по флагам +8),
/// сила (+52) по порогам SkillPowerIcon (порог, значок).
pub fn parse_kai_skill_rank(d: &[u8]) -> HashMap<u32, Vec<u32>> {
	let mut m = HashMap::new();
	let u32at = |o: usize| d.get(o..o + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as usize);
	if d.get(0..4) != Some(b"#TBL") {
		return m;
	}
	let n = u32at(4).unwrap_or(0);
	let mut sec: HashMap<String, (usize, usize, usize)> = HashMap::new();
	for i in 0..n {
		let h = 8 + i * 80;
		let Some(name) = d.get(h..h + 64) else { break };
		let name = String::from_utf8_lossy(name.split(|&c| c == 0).next().unwrap_or(&[])).to_string();
		if let (Some(o), Some(sz), Some(c)) = (u32at(h + 68), u32at(h + 72), u32at(h + 76)) {
			sec.insert(name, (o, sz, c));
		}
	}
	let Some(&(so, ssz, sc)) = sec.get("SkillParam") else { return m };
	let mut th: Vec<(usize, u32)> = sec.get("SkillPowerIcon").map(|&(po, psz, pc)| (0..pc).filter_map(|k| Some((u32at(po + k * psz)?, u32at(po + k * psz + 4)? as u32))).collect()).unwrap_or_default();
	th.sort();
	for k in 0..sc {
		let r = so + k * ssz;
		let Some(kind) = d.get(r + 16).copied() else { break };
		if kind != 2 && kind != 3 {
			continue;
		}
		let mut v = Vec::new();
		if let Some(e) = d.get(r + 142..r + 144).map(|x| u16::from_le_bytes([x[0], x[1]]) as u32)
			&& e > 0 && e < ATLAS_MAX {
				v.push(e);
			}
		let flags: Vec<u8> = d.get(r + 8..r + 16).map(|x| u64::from_le_bytes(x.try_into().unwrap()) as usize).and_then(|p| d.get(p..)).map(|x| x.iter().take_while(|&&c| c != 0).copied().collect()).unwrap_or_default();
		v.extend(kai_range_icon(d.get(r + 32).copied().unwrap_or(0), &flags));
		if let Some(p) = d.get(r + 52..r + 54).map(|x| u16::from_le_bytes([x[0], x[1]]) as usize).filter(|&p| p > 0)
			&& let Some(&(_, icon)) = th.iter().rev().find(|(t, _)| *t <= p).or(th.first()) {
				v.push(icon);
			}
		if !v.is_empty() {
			m.insert(k as u32, v);
		}
	}
	m
}

/// Area icon from the shape byte and the target flags (F: allies, E: enemies).
/// 294 single (enemy), 295 circle (enemy), 296 line, 298 all (enemies), 299 single (ally / self), 300 circle (allies), 301 all allies.
///
/// Калвард: сетка радиуса по байту формы и флагам цели (F — союзники, E — враги).
/// 294 одна (враг), 295 круг (враг), 296 линия, 298 все (враги), 299 одна (союзник/на себя), 300 круг (союзники), 301 все союзники.
fn kai_range_icon(shape: u8, flags: &[u8]) -> Option<u32> {
	let ally = flags.contains(&b'F') || !flags.contains(&b'E');
	if shape & 0x80 != 0 {
		Some(if ally { 301 } else { 298 })
	} else if shape & 0x10 != 0 {
		Some(296)
	} else if shape & 0x20 != 0 {
		Some(if ally { 300 } else { 295 })
	} else if shape & 0x09 != 0 {
		Some(if ally { 299 } else { 294 })
	} else {
		None
	}
}

/// t_item.tbl: for consumables, the effect icon (+28) and the area (+32, target from the flags at +8), as in the inventory.
///
/// Калвард: t_item.tbl — у расходников значок эффекта (+28) и радиус (+32, цель по флагам +8), как в инвентаре.
pub fn parse_kai_item_tail(d: &[u8]) -> HashMap<u32, Vec<u32>> {
	let mut m = HashMap::new();
	let u32at = |o: usize| d.get(o..o + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as usize);
	if d.get(0..4) != Some(b"#TBL") {
		return m;
	}
	for i in 0..u32at(4).unwrap_or(0) {
		let h = 8 + i * 80;
		let Some(name) = d.get(h..h + 64) else { break };
		if name.split(|&c| c == 0).next() != Some(b"ItemTableData".as_slice()) {
			continue;
		}
		let (Some(off), Some(sz), Some(cnt)) = (u32at(h + 68), u32at(h + 72), u32at(h + 76)) else { break };
		if sz < 40 {
			break;
		}
		for k in 0..cnt {
			let r = off + k * sz;
			let Some(e) = d.get(r + 28..r + 30).map(|x| u16::from_le_bytes([x[0], x[1]]) as u32) else { break };
			if e == 0 || e >= ATLAS_MAX {
				continue;
			}
			let flags: Vec<u8> = d.get(r + 8..r + 16).map(|x| u64::from_le_bytes(x.try_into().unwrap()) as usize).and_then(|p| d.get(p..)).map(|x| x.iter().take_while(|&&c| c != 0).copied().collect()).unwrap_or_default();
			let mut v = vec![e];
			v.extend(kai_range_icon(d.get(r + 32).copied().unwrap_or(0), &flags));
			m.insert(k as u32, v);
		}
	}
	m
}

/// Interface texts next to which the game draws an icon by itself (there is no code in the text).
/// Checked against screenshots of the game.
///
/// Калвард: надписи интерфейса, рядом с которыми игра рисует значок сама (кода в тексте нет).
/// Сверено со скриншотами: карта Грим Гартена, плитки Märchen Garten, расшифровка гримуара.
pub fn ui_icon(file: &str, id: &str) -> Option<u32> {
	let f = file.rsplit('/').next().unwrap_or(file);
	if f.starts_with("t_text.") {
		let n: u32 = id.strip_prefix("TextTableData#")?.strip_suffix(".value")?.parse().ok()?;
		return Some(match n {
			955 => 405,
			956 => 406,
			958 => 426,
			962 => 409,
			957 => 408,
			959 => 427,
			960 => 428,
			961 => 429,
			963 => 430,
			964 => 410,
			981 => 1010,
			982 => 1050,
			985 => 1018,
			989 => 1995,
			990 => 1024,
			991 => 901,
			803 => 1011,
			804 | 808 => 1996,
			805 => 900,
			_ => return None,
		});
	}
	if f.starts_with("t_dlc.") && id.starts_with("DLCTableData#") && id.ends_with(".text1") {
		return Some(6);
	}
	if f.starts_with("t_free_dungeon.")
		&& let Some(r) = id.strip_prefix("FreeDungeonMassEffectText#") {
			return match r.split('.').next()? {
				"0" => Some(183),
				"1" => Some(184),
				"2" => Some(185),
				"3" => Some(186),
				"4" => Some(188),
				"5" => Some(182),
				"6" => Some(406),
				"7" => Some(181),
				"8" => Some(187),
				"13" => Some(180),
				"14" => Some(121),
				_ => None,
			};
		}
	None
}


/// Status icons (t_condition_info: ConditionInfoTableData#k.state_name; in Horizon also t_itemhelp ConditionHelpData#k.text1/2).
/// The tables have no icon numbers, so they are matched by the game guide (Status Changes 1–3) and the craft effect icons.
/// Record numbers differ between the games; the game is told by the number of ConditionInfoTableData records:
/// 68 is Horizon, 54 Daybreak, 59 Daybreak II. Where the record has an icon field (Horizon / Daybreak II +84,
/// Daybreak +80), it is used; where it is 0, the icon comes from the game's help.
///
/// Калвард: значки статусов (t_condition_info: ConditionInfoTableData#k.state_name; Horizon — ещё t_itemhelp ConditionHelpData#k.text1/2).
/// В таблицах номера значка нет — сопоставлено по гайду игры (Status Changes 1–3) и значкам эффектов ремёсел.
/// Номера записей у игр разные; игра определяется по числу записей ConditionInfoTableData: 68 — Horizon, 54 — Daybreak, 59 — Daybreak II.
/// Значок статуса: поле записи ConditionInfoTableData (Horizon/DB2 +84, DB1 +80); где там 0 — по справке игры (Щит ОЗ 309, Delay 359).
const COND_HZ: [u32; 68] = [322, 316, 315, 317, 318, 320, 325, 319, 321, 326, 309, 0, 332, 333, 334, 0, 359, 314, 365, 382, 383, 384, 335, 312, 313, 324, 310, 388, 386, 387, 311, 356, 356, 357, 327, 328, 329, 385, 0, 264, 348, 349, 350, 351, 336, 338, 340, 342, 344, 346, 352, 353, 354, 355, 337, 339, 341, 343, 345, 347, 330, 331, 361, 362, 363, 364, 250, 251];
const COND_D1: [u32; 54] = [322, 316, 315, 317, 318, 320, 325, 319, 321, 326, 309, 0, 332, 333, 334, 0, 359, 314, 335, 312, 313, 324, 310, 311, 356, 327, 328, 329, 348, 349, 350, 351, 336, 338, 340, 342, 344, 346, 352, 353, 354, 355, 337, 339, 341, 343, 345, 347, 330, 331, 361, 362, 363, 364];
const COND_D2: [u32; 59] = [322, 316, 315, 317, 318, 320, 325, 319, 321, 326, 309, 0, 332, 333, 334, 0, 359, 314, 365, 335, 312, 313, 324, 310, 388, 386, 387, 311, 356, 357, 327, 328, 329, 348, 349, 350, 351, 336, 338, 340, 342, 344, 346, 352, 353, 354, 355, 337, 339, 341, 343, 345, 347, 330, 331, 361, 362, 363, 364];
/// Horizon, t_itemhelp ConditionHelpData#k (status names in tooltips: "Rot %d%%").
///
/// Horizon, t_itemhelp ConditionHelpData#k (названия статусов в подсказках: «Rot %d%%»).
const COND_HELP_HZ: [u32; 21] = [322, 316, 315, 317, 318, 320, 325, 319, 321, 326, 0, 0, 333, 334, 314, 314, 335, 312, 313, 324, 311];

pub fn cond_icons(d: &calvard_tool::calvard::compare::Data) -> HashMap<usize, u32> {
	let idx = |id: &str, pre: &str| -> Option<(usize, String)> {
		let (k, f) = id.strip_prefix(pre)?.split_once('.')?;
		Some((k.parse().ok()?, f.to_string()))
	};
	let fname = |p: &str| p.rsplit('/').next().unwrap_or(p).to_string();
	let mut rows = 0usize;
	for p in &d.pairs {
		if fname(&p.file).starts_with("t_condition_info.")
			&& let Some((k, _)) = idx(&p.id, "ConditionInfoTableData#") {
				rows = rows.max(k + 1);
			}
	}
	let table: &[u32] = match rows {
		68 => &COND_HZ,
		54 => &COND_D1,
		59 => &COND_D2,
		_ => &[],
	};
	let mut m = HashMap::new();
	for (i, p) in d.pairs.iter().enumerate() {
		let f = fname(&p.file);
		let icon = if f.starts_with("t_condition_info.") {
			idx(&p.id, "ConditionInfoTableData#").filter(|(_, f)| f == "state_name").and_then(|(k, _)| table.get(k).copied())
		} else if f.starts_with("t_itemhelp.") && rows == 68 {
			idx(&p.id, "ConditionHelpData#").filter(|(_, f)| f == "text1" || f == "text2").and_then(|(k, _)| COND_HELP_HZ.get(k).copied())
		} else {
			None
		};
		let icon = icon.or_else(|| p.en.as_ref().filter(|s| s.text.trim() == "Stun").map(|_| 323));
		if let Some(c) = icon.filter(|&c| c > 0) {
			m.insert(i, c);
		}
	}
	m
}

/// Lines whose icon is stored in another field of the same record ("<I88>" next to "Time Quartz"):
/// index of the pair with the text -> icon number.
///
/// Калвард: строки, у которых значок записан в соседнем поле той же записи («<I88>» рядом с «Time Quartz»):
/// индекс пары с текстом -> номер значка.
pub fn sibling_icons(d: &calvard_tool::calvard::compare::Data) -> HashMap<usize, u32> {
	let mut icon_of: HashMap<(String, String), u32> = HashMap::new();
	for p in &d.pairs {
		let Some(t) = p.en.as_ref().map(|s| s.text.trim().to_string()) else { continue };
		if let Some(n) = t.strip_prefix("<I").and_then(|x| x.strip_suffix('>')).and_then(|x| x.parse::<u32>().ok())
			&& let Some((rec, _)) = p.id.rsplit_once('.') {
				icon_of.insert((p.file.clone(), rec.to_string()), n);
			}
	}
	let mut m = HashMap::new();
	for (i, p) in d.pairs.iter().enumerate() {
		if !p.id.starts_with("FreeDungeonReward#") {
			continue;
		}
		let Some((rec, field)) = p.id.rsplit_once('.') else { continue };
		if field == "text"
			&& let Some(&n) = icon_of.get(&(p.file.clone(), rec.to_string())) {
				m.insert(i, n);
			}
	}
	m
}

/// Placeholder character -> code number.
///
/// Символ-заместитель -> номер кода.
pub fn code_of(c: char) -> Option<u32> {
	let v = c as u32;
	(SENT0..SENT0 + 0xFFFF).contains(&v).then(|| v - SENT0)
}

/// All <In> codes in the Russian text: number -> (how many times, an example of the text around it).
///
/// Все коды <In> в русском тексте: номер -> (сколько раз, пример текста вокруг).
pub fn scan(texts: impl Iterator<Item = String>) -> BTreeMap<u32, (usize, String)> {
	let mut m: BTreeMap<u32, (usize, String)> = BTreeMap::new();
	for t in texts {
		let marked = mark_codes(&t);
		if !marked.chars().any(|c| code_of(c).is_some()) {
			continue;
		}
		let clean = calvard_tool::calvard::compare::clean(&marked, true);
		let chars: Vec<char> = clean.chars().collect();
		for (i, &c) in chars.iter().enumerate() {
			if let Some(n) = code_of(c) {
				let e = m.entry(n).or_insert((0, String::new()));
				e.0 += 1;
				if e.1.is_empty() {
					let a = i.saturating_sub(40);
					let b = (i + 40).min(chars.len());
					let s: String = chars[a..b].iter().map(|&c| if code_of(c) == Some(n) && c == chars[i] { '▮' } else if code_of(c).is_some() { '◦' } else if c == '\n' { ' ' } else { c }).collect();
					e.1 = format!("{}{}{}", if a > 0 { "…" } else { "" }, s.trim(), if b < chars.len() { "…" } else { "" });
				}
			}
		}
	}
	m
}


#[cfg(test)]
mod tests {
	use super::*;

	/// Number of records in a #TBL section.
	///
	/// Число записей раздела #TBL.
	fn tbl_rows(d: &[u8], section: &str) -> usize {
		let u32at = |o: usize| d.get(o..o + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as usize);
		(0..u32at(4).unwrap_or(0)).find_map(|i| (d.get(8 + i * 80..8 + i * 80 + 64)?.split(|&c| c == 0).next()? == section.as_bytes()).then(|| u32at(8 + i * 80 + 76)).flatten()).unwrap_or(0)
	}

	#[test]
	fn used_cells() {
		let Ok(dir) = std::env::var("USED_CELLS") else { return };
		let dir = std::path::Path::new(&dir);
		let mut cells = std::collections::BTreeSet::new();
		if let Ok(b) = std::fs::read(dir.join("t_item.tbl")) {
			cells.extend(parse_kai_t_item(&b).into_values());
			cells.extend(parse_kai_item_tail(&b).into_values().flatten());
		}
		let rows = std::fs::read(dir.join("t_condition_info.tbl")).ok().map(|b| tbl_rows(&b, "ConditionInfoTableData")).unwrap_or(0);
		let table: &[u32] = match rows {
			68 => &COND_HZ,
			54 => &COND_D1,
			59 => &COND_D2,
			_ => &[],
		};
		cells.extend(table.iter().copied().filter(|&c| c > 0));
		if rows == 68 {
			cells.extend(COND_HELP_HZ.iter().copied().filter(|&c| c > 0));
		}
		cells.insert(323);
		if dir.join("t_dlc.tbl").is_file() {
			cells.insert(6);
		}
		for n in 800..1000 {
			cells.extend(ui_icon("t_text.tbl", &format!("TextTableData#{n}.value")));
		}
		if dir.join("t_free_dungeon.tbl").is_file() {
			for k in 0..20 {
				cells.extend(ui_icon("t_free_dungeon.tbl", &format!("FreeDungeonMassEffectText#{k}.text")));
			}
		}
		if let Ok(b) = std::fs::read(dir.join("t_skill.tbl")) {
			cells.extend(parse_kai_t_skill(&b).into_values());
			cells.extend(parse_kai_skill_rank(&b).into_values().flatten());
		}
		if let Ok(b) = std::fs::read(dir.join("t_itemhelp.tbl")) {
			for (sec, at) in [("SkillRangeHelpData", 16), ("SkillEffectHelpData", 68), ("SkillEffectHelpData", 64), ("SkillItemStatusData", 32), ("AttrTypeHelpData", 16)] {
				cells.extend(parse_kai_section_icon(&b, sec, at).into_values());
			}
		}
		for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
			let b = std::fs::read(e.path()).unwrap_or_default();
			let t = String::from_utf8_lossy(&b);
			for (i, _) in t.match_indices("<I") {
				let n: String = t[i + 2..].chars().take_while(|c| c.is_ascii_digit()).collect();
				if let Ok(n) = n.parse::<u32>() {
					cells.insert(n);
				}
			}
		}
		let s: Vec<String> = cells.into_iter().filter(|&c| c < ATLAS_MAX).map(|c| c.to_string()).collect();
		println!("CELLS {}", s.join(" "));
	}
}
