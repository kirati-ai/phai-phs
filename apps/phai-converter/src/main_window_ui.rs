// Made by Phai Studio from main_window.phf - do not change this file; change the form.
// Everything here is written again on every save.

#![allow(dead_code, unused_imports, unused_variables, clippy::all)]

use phai_ui::controls;
use phai_ui::layout::{scale, unscale, Anchor, Dock, Item, Layout, Rect};
use phai_ui::text::t;
use phai_ui::theme;
use phai_ui::win::{self, wide};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{self, HFONT};
use windows::Win32::UI::WindowsAndMessaging as wm;

/// Every English sentence this window shows - for the project's Thai table and its test.
pub const TEXTS: &[&str] = &[
    "แปลงโค\u{e49}ดไผ\u{e48} · Phai Converter",
    "เล\u{e37}อกเว\u{e47}บต\u{e49}นทาง ท\u{e35}\u{e48}เก\u{e47}บผล และฐานข\u{e49}อม\u{e39}ล แล\u{e49}วกดเร\u{e34}\u{e48}มแปลง",
    "Settings",
    "Convert",
    "1  ต\u{e49}นทาง",
    "ภาษา",
    "ให\u{e49}โปรแกรมด\u{e39}ให\u{e49}",
    "PHP",
    "TypeScript (กำล\u{e31}งมา)",
    "โฟลเดอร\u{e4c}",
    "เล\u{e37}อก...",
    "ย\u{e31}งไม\u{e48}ได\u{e49}เล\u{e37}อกโฟลเดอร\u{e4c}ของเว\u{e47}บ",
    "2  ปลายทาง",
    "โปรแกรมจะเสนอให\u{e49}เม\u{e37}\u{e48}อเล\u{e37}อกต\u{e49}นทาง",
    "3  ฐานข\u{e49}อม\u{e39}ล",
    "ใช\u{e49}ฐานเด\u{e34}ม (MySQL, MariaDB)",
    "ย\u{e49}ายเข\u{e49}าฐานข\u{e49}อม\u{e39}ลไผ\u{e48}",
    "ย\u{e31}งไม\u{e48}ต\u{e48}อ",
    "เคร\u{e37}\u{e48}อง",
    "พอร\u{e4c}ต",
    "ช\u{e37}\u{e48}อฐาน",
    "ผ\u{e39}\u{e49}ใช\u{e49}",
    "รห\u{e31}สผ\u{e48}าน",
    "ทดสอบ",
    "รห\u{e31}สผ\u{e48}านใช\u{e49}ตอนแปลงเท\u{e48}าน\u{e31}\u{e49}น ไม\u{e48}เข\u{e35}ยนลงไฟล\u{e4c}ใด",
    "ย\u{e31}งขาด: โฟลเดอร\u{e4c}ต\u{e49}นทาง",
    "เร\u{e34}\u{e48}มแปลง",
    "1 ต\u{e31}\u{e49}งค\u{e48}า  ›  2 ตรวจและแปลง  ›  3 ลองร\u{e31}น  ›  4 ผล",
    "-",
    "ไฟล\u{e4c} PHP",
    "บรรท\u{e31}ด",
    "อ\u{e48}านไม\u{e48}ได\u{e49}",
    "จ\u{e38}ดน\u{e35}\u{e49}ต\u{e49}องด\u{e39}",
    "กำล\u{e31}งเตร\u{e35}ยม...",
    "สถานะ",
    "ไฟล\u{e4c}",
    "ต\u{e49}องด\u{e39}",
    "class",
    "function",
    "คล\u{e34}กไฟล\u{e4c}ในตารางเพ\u{e37}\u{e48}อด\u{e39}โค\u{e49}ดและจ\u{e38}ดท\u{e35}\u{e48}ต\u{e49}องด\u{e39}",
    "บ\u{e31}นท\u{e36}ก",
    "‹ กล\u{e31}บ",
    "หย\u{e38}ด",
    "เป\u{e34}ดโฟลเดอร\u{e4c}ผล",
    "เป\u{e34}ดรายงาน",
    "ลองร\u{e31}น ›",
];

const ID_LANGUAGE_CHANGED: i32 = 1000;
const ID_FROM_CHANGED: i32 = 1001;
const ID_FROM_BROWSE_CLICKED: i32 = 1002;
const ID_TO_CHANGED: i32 = 1003;
const ID_TO_BROWSE_CLICKED: i32 = 1004;
const ID_DB_KIND_CHANGED: i32 = 1005;
const ID_DB_CHANGED: i32 = 1006;
const ID_DB_TEST_CLICKED: i32 = 1007;
const ID_START_CLICKED: i32 = 1008;
const ID_SHOW_LOG_CLICKED: i32 = 1009;
const ID_BACK_CLICKED: i32 = 1010;
const ID_STOP_CLICKED: i32 = 1011;
const ID_OPEN_OUT_CLICKED: i32 = 1012;
const ID_OPEN_REPORT_CLICKED: i32 = 1013;
const ID_NEXT_CLICKED: i32 = 1014;
const ID_PUMP_TICKED: i32 = 1015;
const ID_TOOLBAR: i32 = 1999;
const CONTROL_HEADING: i32 = 2000;
const CONTROL_SUBHEADING: i32 = 2001;
const CONTROL_PAGES: i32 = 2002;
const CONTROL_FROM_BOX: i32 = 2003;
const CONTROL_LANGUAGE_LABEL: i32 = 2004;
const CONTROL_LANGUAGE: i32 = 2005;
const CONTROL_FROM_LABEL: i32 = 2006;
const CONTROL_FROM_FOLDER: i32 = 2007;
const CONTROL_FROM_BROWSE: i32 = 2008;
const CONTROL_FROM_NOTE: i32 = 2009;
const CONTROL_TO_BOX: i32 = 2010;
const CONTROL_TO_LABEL: i32 = 2011;
const CONTROL_TO_FOLDER: i32 = 2012;
const CONTROL_TO_BROWSE: i32 = 2013;
const CONTROL_TO_NOTE: i32 = 2014;
const CONTROL_DB_BOX: i32 = 2015;
const CONTROL_DB_KEEP: i32 = 2016;
const CONTROL_DB_MOVE: i32 = 2017;
const CONTROL_DB_NONE: i32 = 2018;
const CONTROL_HOST_LABEL: i32 = 2019;
const CONTROL_DB_HOST: i32 = 2020;
const CONTROL_PORT_LABEL: i32 = 2021;
const CONTROL_DB_PORT: i32 = 2022;
const CONTROL_NAME_LABEL: i32 = 2023;
const CONTROL_DB_NAME: i32 = 2024;
const CONTROL_USER_LABEL: i32 = 2025;
const CONTROL_DB_USER: i32 = 2026;
const CONTROL_PASS_LABEL: i32 = 2027;
const CONTROL_DB_PASS: i32 = 2028;
const CONTROL_DB_TEST: i32 = 2029;
const CONTROL_DB_NOTE: i32 = 2030;
const CONTROL_READY_NOTE: i32 = 2031;
const CONTROL_START: i32 = 2032;
const CONTROL_STEPS: i32 = 2033;
const CONTROL_FILES_STAT: i32 = 2034;
const CONTROL_LINES_STAT: i32 = 2035;
const CONTROL_BAD_STAT: i32 = 2036;
const CONTROL_HARD_STAT: i32 = 2037;
const CONTROL_FILES_CAPTION: i32 = 2038;
const CONTROL_LINES_CAPTION: i32 = 2039;
const CONTROL_BAD_CAPTION: i32 = 2040;
const CONTROL_HARD_CAPTION: i32 = 2041;
const CONTROL_WORK: i32 = 2042;
const CONTROL_WORK_NOTE: i32 = 2043;
const CONTROL_FILES: i32 = 2044;
const CONTROL_DETAIL: i32 = 2045;
const CONTROL_SHOW_LOG: i32 = 2046;
const CONTROL_CODE: i32 = 2047;
const CONTROL_LOG: i32 = 2048;
const CONTROL_BACK: i32 = 2049;
const CONTROL_STOP: i32 = 2050;
const CONTROL_OPEN_OUT: i32 = 2051;
const CONTROL_OPEN_REPORT: i32 = 2052;
const CONTROL_NEXT: i32 = 2053;
const CONTROL_PUMP: i32 = 2054;

/// The window and every control in it, by the ids the form gives them.
pub struct MainWindowUi {
    pub hwnd: HWND,
    pub font: HFONT,
    /// The Label `heading` on this window: `ui.heading.` lists what it can do.
    /// ไทย: Label ชื่อ heading บนหน้าต่างนี้ - พิมพ์ ui.heading. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub heading: phai_ui::ctl::Label,
    /// The Label `subheading` on this window: `ui.subheading.` lists what it can do.
    /// ไทย: Label ชื่อ subheading บนหน้าต่างนี้ - พิมพ์ ui.subheading. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub subheading: phai_ui::ctl::Label,
    /// The TabControl `pages` on this window: `ui.pages.` lists what it can do.
    /// ไทย: TabControl ชื่อ pages บนหน้าต่างนี้ - พิมพ์ ui.pages. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub pages: phai_ui::ctl::TabControl,
    /// The GroupBox `from_box` on this window: `ui.from_box.` lists what it can do.
    /// ไทย: GroupBox ชื่อ from_box บนหน้าต่างนี้ - พิมพ์ ui.from_box. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub from_box: phai_ui::ctl::GroupBox,
    /// The Label `language_label` on this window: `ui.language_label.` lists what it can do.
    /// ไทย: Label ชื่อ language_label บนหน้าต่างนี้ - พิมพ์ ui.language_label. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub language_label: phai_ui::ctl::Label,
    /// The ComboBox `language` on this window: `ui.language.` lists what it can do.
    /// ไทย: ComboBox ชื่อ language บนหน้าต่างนี้ - พิมพ์ ui.language. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub language: phai_ui::ctl::ComboBox,
    /// The Label `from_label` on this window: `ui.from_label.` lists what it can do.
    /// ไทย: Label ชื่อ from_label บนหน้าต่างนี้ - พิมพ์ ui.from_label. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub from_label: phai_ui::ctl::Label,
    /// The TextBox `from_folder` on this window: `ui.from_folder.` lists what it can do.
    /// ไทย: TextBox ชื่อ from_folder บนหน้าต่างนี้ - พิมพ์ ui.from_folder. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub from_folder: phai_ui::ctl::TextBox,
    /// The Button `from_browse` on this window: `ui.from_browse.` lists what it can do.
    /// ไทย: Button ชื่อ from_browse บนหน้าต่างนี้ - พิมพ์ ui.from_browse. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub from_browse: phai_ui::ctl::Button,
    /// The Label `from_note` on this window: `ui.from_note.` lists what it can do.
    /// ไทย: Label ชื่อ from_note บนหน้าต่างนี้ - พิมพ์ ui.from_note. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub from_note: phai_ui::ctl::Label,
    /// The GroupBox `to_box` on this window: `ui.to_box.` lists what it can do.
    /// ไทย: GroupBox ชื่อ to_box บนหน้าต่างนี้ - พิมพ์ ui.to_box. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub to_box: phai_ui::ctl::GroupBox,
    /// The Label `to_label` on this window: `ui.to_label.` lists what it can do.
    /// ไทย: Label ชื่อ to_label บนหน้าต่างนี้ - พิมพ์ ui.to_label. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub to_label: phai_ui::ctl::Label,
    /// The TextBox `to_folder` on this window: `ui.to_folder.` lists what it can do.
    /// ไทย: TextBox ชื่อ to_folder บนหน้าต่างนี้ - พิมพ์ ui.to_folder. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub to_folder: phai_ui::ctl::TextBox,
    /// The Button `to_browse` on this window: `ui.to_browse.` lists what it can do.
    /// ไทย: Button ชื่อ to_browse บนหน้าต่างนี้ - พิมพ์ ui.to_browse. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub to_browse: phai_ui::ctl::Button,
    /// The Label `to_note` on this window: `ui.to_note.` lists what it can do.
    /// ไทย: Label ชื่อ to_note บนหน้าต่างนี้ - พิมพ์ ui.to_note. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub to_note: phai_ui::ctl::Label,
    /// The GroupBox `db_box` on this window: `ui.db_box.` lists what it can do.
    /// ไทย: GroupBox ชื่อ db_box บนหน้าต่างนี้ - พิมพ์ ui.db_box. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub db_box: phai_ui::ctl::GroupBox,
    /// The RadioButton `db_keep` on this window: `ui.db_keep.` lists what it can do.
    /// ไทย: RadioButton ชื่อ db_keep บนหน้าต่างนี้ - พิมพ์ ui.db_keep. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub db_keep: phai_ui::ctl::RadioButton,
    /// The RadioButton `db_move` on this window: `ui.db_move.` lists what it can do.
    /// ไทย: RadioButton ชื่อ db_move บนหน้าต่างนี้ - พิมพ์ ui.db_move. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub db_move: phai_ui::ctl::RadioButton,
    /// The RadioButton `db_none` on this window: `ui.db_none.` lists what it can do.
    /// ไทย: RadioButton ชื่อ db_none บนหน้าต่างนี้ - พิมพ์ ui.db_none. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub db_none: phai_ui::ctl::RadioButton,
    /// The Label `host_label` on this window: `ui.host_label.` lists what it can do.
    /// ไทย: Label ชื่อ host_label บนหน้าต่างนี้ - พิมพ์ ui.host_label. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub host_label: phai_ui::ctl::Label,
    /// The TextBox `db_host` on this window: `ui.db_host.` lists what it can do.
    /// ไทย: TextBox ชื่อ db_host บนหน้าต่างนี้ - พิมพ์ ui.db_host. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub db_host: phai_ui::ctl::TextBox,
    /// The Label `port_label` on this window: `ui.port_label.` lists what it can do.
    /// ไทย: Label ชื่อ port_label บนหน้าต่างนี้ - พิมพ์ ui.port_label. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub port_label: phai_ui::ctl::Label,
    /// The TextBox `db_port` on this window: `ui.db_port.` lists what it can do.
    /// ไทย: TextBox ชื่อ db_port บนหน้าต่างนี้ - พิมพ์ ui.db_port. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub db_port: phai_ui::ctl::TextBox,
    /// The Label `name_label` on this window: `ui.name_label.` lists what it can do.
    /// ไทย: Label ชื่อ name_label บนหน้าต่างนี้ - พิมพ์ ui.name_label. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub name_label: phai_ui::ctl::Label,
    /// The TextBox `db_name` on this window: `ui.db_name.` lists what it can do.
    /// ไทย: TextBox ชื่อ db_name บนหน้าต่างนี้ - พิมพ์ ui.db_name. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub db_name: phai_ui::ctl::TextBox,
    /// The Label `user_label` on this window: `ui.user_label.` lists what it can do.
    /// ไทย: Label ชื่อ user_label บนหน้าต่างนี้ - พิมพ์ ui.user_label. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub user_label: phai_ui::ctl::Label,
    /// The TextBox `db_user` on this window: `ui.db_user.` lists what it can do.
    /// ไทย: TextBox ชื่อ db_user บนหน้าต่างนี้ - พิมพ์ ui.db_user. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub db_user: phai_ui::ctl::TextBox,
    /// The Label `pass_label` on this window: `ui.pass_label.` lists what it can do.
    /// ไทย: Label ชื่อ pass_label บนหน้าต่างนี้ - พิมพ์ ui.pass_label. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub pass_label: phai_ui::ctl::Label,
    /// The TextBox `db_pass` on this window: `ui.db_pass.` lists what it can do.
    /// ไทย: TextBox ชื่อ db_pass บนหน้าต่างนี้ - พิมพ์ ui.db_pass. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub db_pass: phai_ui::ctl::TextBox,
    /// The Button `db_test` on this window: `ui.db_test.` lists what it can do.
    /// ไทย: Button ชื่อ db_test บนหน้าต่างนี้ - พิมพ์ ui.db_test. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub db_test: phai_ui::ctl::Button,
    /// The Label `db_note` on this window: `ui.db_note.` lists what it can do.
    /// ไทย: Label ชื่อ db_note บนหน้าต่างนี้ - พิมพ์ ui.db_note. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub db_note: phai_ui::ctl::Label,
    /// The Label `ready_note` on this window: `ui.ready_note.` lists what it can do.
    /// ไทย: Label ชื่อ ready_note บนหน้าต่างนี้ - พิมพ์ ui.ready_note. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub ready_note: phai_ui::ctl::Label,
    /// The Button `start` on this window: `ui.start.` lists what it can do.
    /// ไทย: Button ชื่อ start บนหน้าต่างนี้ - พิมพ์ ui.start. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub start: phai_ui::ctl::Button,
    /// The Label `steps` on this window: `ui.steps.` lists what it can do.
    /// ไทย: Label ชื่อ steps บนหน้าต่างนี้ - พิมพ์ ui.steps. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub steps: phai_ui::ctl::Label,
    /// The Label `files_stat` on this window: `ui.files_stat.` lists what it can do.
    /// ไทย: Label ชื่อ files_stat บนหน้าต่างนี้ - พิมพ์ ui.files_stat. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub files_stat: phai_ui::ctl::Label,
    /// The Label `lines_stat` on this window: `ui.lines_stat.` lists what it can do.
    /// ไทย: Label ชื่อ lines_stat บนหน้าต่างนี้ - พิมพ์ ui.lines_stat. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub lines_stat: phai_ui::ctl::Label,
    /// The Label `bad_stat` on this window: `ui.bad_stat.` lists what it can do.
    /// ไทย: Label ชื่อ bad_stat บนหน้าต่างนี้ - พิมพ์ ui.bad_stat. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub bad_stat: phai_ui::ctl::Label,
    /// The Label `hard_stat` on this window: `ui.hard_stat.` lists what it can do.
    /// ไทย: Label ชื่อ hard_stat บนหน้าต่างนี้ - พิมพ์ ui.hard_stat. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub hard_stat: phai_ui::ctl::Label,
    /// The Label `files_caption` on this window: `ui.files_caption.` lists what it can do.
    /// ไทย: Label ชื่อ files_caption บนหน้าต่างนี้ - พิมพ์ ui.files_caption. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub files_caption: phai_ui::ctl::Label,
    /// The Label `lines_caption` on this window: `ui.lines_caption.` lists what it can do.
    /// ไทย: Label ชื่อ lines_caption บนหน้าต่างนี้ - พิมพ์ ui.lines_caption. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub lines_caption: phai_ui::ctl::Label,
    /// The Label `bad_caption` on this window: `ui.bad_caption.` lists what it can do.
    /// ไทย: Label ชื่อ bad_caption บนหน้าต่างนี้ - พิมพ์ ui.bad_caption. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub bad_caption: phai_ui::ctl::Label,
    /// The Label `hard_caption` on this window: `ui.hard_caption.` lists what it can do.
    /// ไทย: Label ชื่อ hard_caption บนหน้าต่างนี้ - พิมพ์ ui.hard_caption. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub hard_caption: phai_ui::ctl::Label,
    /// The ProgressBar `work` on this window: `ui.work.` lists what it can do.
    /// ไทย: ProgressBar ชื่อ work บนหน้าต่างนี้ - พิมพ์ ui.work. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub work: phai_ui::ctl::ProgressBar,
    /// The Label `work_note` on this window: `ui.work_note.` lists what it can do.
    /// ไทย: Label ชื่อ work_note บนหน้าต่างนี้ - พิมพ์ ui.work_note. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub work_note: phai_ui::ctl::Label,
    /// The Grid `files` on this window: `ui.files.` lists what it can do.
    /// ไทย: Grid ชื่อ files บนหน้าต่างนี้ - พิมพ์ ui.files. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub files: phai_ui::ctl::Grid,
    /// The Label `detail` on this window: `ui.detail.` lists what it can do.
    /// ไทย: Label ชื่อ detail บนหน้าต่างนี้ - พิมพ์ ui.detail. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub detail: phai_ui::ctl::Label,
    /// The Button `show_log` on this window: `ui.show_log.` lists what it can do.
    /// ไทย: Button ชื่อ show_log บนหน้าต่างนี้ - พิมพ์ ui.show_log. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub show_log: phai_ui::ctl::Button,
    /// The TextBox `code` on this window: `ui.code.` lists what it can do.
    /// ไทย: TextBox ชื่อ code บนหน้าต่างนี้ - พิมพ์ ui.code. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub code: phai_ui::ctl::TextBox,
    /// The TextBox `log` on this window: `ui.log.` lists what it can do.
    /// ไทย: TextBox ชื่อ log บนหน้าต่างนี้ - พิมพ์ ui.log. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub log: phai_ui::ctl::TextBox,
    /// The Button `back` on this window: `ui.back.` lists what it can do.
    /// ไทย: Button ชื่อ back บนหน้าต่างนี้ - พิมพ์ ui.back. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub back: phai_ui::ctl::Button,
    /// The Button `stop` on this window: `ui.stop.` lists what it can do.
    /// ไทย: Button ชื่อ stop บนหน้าต่างนี้ - พิมพ์ ui.stop. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub stop: phai_ui::ctl::Button,
    /// The Button `open_out` on this window: `ui.open_out.` lists what it can do.
    /// ไทย: Button ชื่อ open_out บนหน้าต่างนี้ - พิมพ์ ui.open_out. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub open_out: phai_ui::ctl::Button,
    /// The Button `open_report` on this window: `ui.open_report.` lists what it can do.
    /// ไทย: Button ชื่อ open_report บนหน้าต่างนี้ - พิมพ์ ui.open_report. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub open_report: phai_ui::ctl::Button,
    /// The Button `next` on this window: `ui.next.` lists what it can do.
    /// ไทย: Button ชื่อ next บนหน้าต่างนี้ - พิมพ์ ui.next. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub next: phai_ui::ctl::Button,
    /// The Timer `pump` on this window: `ui.pump.` lists what it can do.
    /// ไทย: Timer ชื่อ pump บนหน้าต่างนี้ - พิมพ์ ui.pump. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub pump: phai_ui::ctl::Timer,
    layout: Layout,
}

/// What the window tells the program. Every method does nothing until the program says otherwise.
pub trait MainWindowEvents {
    /// The window is made and about to show.
    fn loaded(&mut self, ui: &MainWindowUi) {}
    fn language_changed(&mut self, ui: &MainWindowUi) {}
    fn from_changed(&mut self, ui: &MainWindowUi) {}
    fn from_browse_clicked(&mut self, ui: &MainWindowUi) {}
    fn to_changed(&mut self, ui: &MainWindowUi) {}
    fn to_browse_clicked(&mut self, ui: &MainWindowUi) {}
    fn db_kind_changed(&mut self, ui: &MainWindowUi) {}
    fn db_changed(&mut self, ui: &MainWindowUi) {}
    fn db_test_clicked(&mut self, ui: &MainWindowUi) {}
    fn start_clicked(&mut self, ui: &MainWindowUi) {}
    fn show_log_clicked(&mut self, ui: &MainWindowUi) {}
    fn back_clicked(&mut self, ui: &MainWindowUi) {}
    fn stop_clicked(&mut self, ui: &MainWindowUi) {}
    fn open_out_clicked(&mut self, ui: &MainWindowUi) {}
    fn open_report_clicked(&mut self, ui: &MainWindowUi) {}
    fn next_clicked(&mut self, ui: &MainWindowUi) {}
    fn pump_ticked(&mut self, ui: &MainWindowUi) {}
    fn closed(&mut self, ui: &MainWindowUi) {}
    fn file_chosen(&mut self, ui: &MainWindowUi) {}
}

struct Host<E> {
    ui: MainWindowUi,
    events: E,
    /// The program's main window: the program ends with it.
    main: bool,
}

impl MainWindowUi {
    /// Makes the window and runs it until it is closed.
    pub fn run<E: MainWindowEvents + 'static>(events: E) {
        let hwnd = Self::create(events);
        win::run_loop(Some(hwnd));
    }

    /// Makes the window and shows it; the caller runs the message loop.
    pub fn create<E: MainWindowEvents + 'static>(events: E) -> HWND {
        Self::make(None, events)
    }

    /// Opens this window inside `parent`, an MDI container (`is_mdi_container`), as WinForms'
    /// `MdiParent` and `Show()`; it closes with it.
    pub fn show_mdi_child<E: MainWindowEvents + 'static>(parent: HWND, events: E) -> HWND {
        phai_ui::mdi::set_next_parent(parent);
        Self::make(Some(parent), events)
    }

    /// Shows this window beside `owner` (another window of the program) and returns at once,
    /// as `Show()` in WinForms. Closing it leaves the program running.
    pub fn show<E: MainWindowEvents + 'static>(owner: HWND, events: E) -> HWND {
        Self::make(Some(owner), events)
    }

    /// Shows this window over `owner` and waits until it is closed, `owner` taking no input
    /// meanwhile - as `ShowDialog()` in WinForms. What it answers: the DialogResult of the
    /// button that closed it, or `Cancel`.
    pub fn show_dialog<E: MainWindowEvents + 'static>(owner: HWND, events: E) -> phai_ui::form::DialogResult {
        let hwnd = Self::make(Some(owner), events);
        win::modal_loop(hwnd, owner);
        phai_ui::form::take_result(hwnd)
    }

    /// As [`Self::show_dialog`], `events` given back when the window has closed - to read what
    /// was typed in it, as a WinForms form's fields after `ShowDialog()`:
    /// `if let (DialogResult::Ok, Some(f)) = Ui::show_dialog_for(owner, f) { f.answer }`.
    pub fn show_dialog_for<E: MainWindowEvents + 'static>(owner: HWND, events: E) -> (phai_ui::form::DialogResult, Option<E>) {
        let hwnd = Self::make(Some(owner), events);
        phai_ui::form::want_back(hwnd);
        win::modal_loop(hwnd, owner);
        (phai_ui::form::take_result(hwnd), phai_ui::form::take_kept::<E>(hwnd))
    }

    fn make<E: MainWindowEvents + 'static>(owner: Option<HWND>, events: E) -> HWND {
        win::init();
        if let Ok(sheet) = theme::Theme::parse(include_str!("theme.css")) {
            theme::set_from_form(sheet);
        }
        let class = win::register("Phai.MainWindow", Some(proc_::<E>), None);
        let title = wide(t("แปลงโค\u{e49}ดไผ\u{e48} · Phai Converter"));
        let (style, ex) = phai_ui::form::frame("sizable", true, true, true, false);
        let main = owner.is_none();
        let over = owner;
        unsafe {
            // Inside an MDI container when show_mdi_child asked; a window of its own otherwise.
            let mdi_frame = phai_ui::mdi::take_next();
            let hwnd = match mdi_frame {
                Some(frame) => phai_ui::mdi::create_child(frame, &class, &title, style),
                None => wm::CreateWindowExW(ex, PCWSTR(class.as_ptr()), PCWSTR(title.as_ptr()), style, wm::CW_USEDEFAULT, wm::CW_USEDEFAULT, 100, 100, owner, None, Some(win::instance()), None).unwrap_or_default(),
            };
            let ui = Self::build(hwnd);
            let mut host = Box::new(Host { ui, events, main });
            host.events.loaded(&host.ui);
            let shown = win::visible_flag(host.ui.pages.hwnd());
            host.ui.show_page(if shown { host.ui.pages.selected_index() } else { usize::MAX });
            win::set_state(hwnd, host);
            win::theme_frame(hwnd);
            let style = wm::GetWindowLongW(hwnd, wm::GWL_STYLE) as u32;
            let ex = wm::GetWindowLongW(hwnd, wm::GWL_EXSTYLE) as u32;
            let mut r = RECT { left: 0, top: 0, right: win::px(hwnd, 760), bottom: win::px(hwnd, 640) };
            let _ = windows::Win32::UI::HiDpi::AdjustWindowRectExForDpi(&mut r, wm::WINDOW_STYLE(style), false, wm::WINDOW_EX_STYLE(ex), win::dpi(hwnd) as u32);
            let _ = wm::SetWindowPos(hwnd, None, 0, 0, r.right - r.left, r.bottom - r.top, wm::SWP_NOMOVE | wm::SWP_NOZORDER | wm::SWP_NOACTIVATE);
            if mdi_frame.is_some() {
                // Windows places a child form inside its container.
            } else if let Some(o) = over {
                win::center_on(hwnd, o);
            } else {
                win::center_on_screen(hwnd);
            }
            if mdi_frame.is_some() {
                win::show(hwnd, true);
            } else {
                win::show_top(hwnd);
            }
            // A debug build follows the theme file as it is saved.
            #[cfg(debug_assertions)]
            win::watch_theme(hwnd, std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src/theme.css")));
            // F12 in a debug build: the Live Inspector, which saves into the form.
            #[cfg(debug_assertions)]
            phai_ui::inspect::attach(hwnd, std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src/main_window.phf")));
            hwnd
        }
    }

    fn build(hwnd: HWND) -> MainWindowUi {
        let font = win::font(hwnd, 10, false);
        let dpi = win::dpi(hwnd);
        #[allow(unused_mut)]
        let mut layout = Layout::new((760, 640));
        let heading = win::label(hwnd, t("แปลงโค\u{e49}ดไผ\u{e48} · Phai Converter"), CONTROL_HEADING, font);
        win::set_css(heading, "title", "heading");
        layout.add(heading, Item { bounds: Rect::new(24, 16, 712, 36), dock: Dock::None, anchor: Anchor { left: true, top: true, right: true, bottom: false } });
        let subheading = win::label(hwnd, t("เล\u{e37}อกเว\u{e47}บต\u{e49}นทาง ท\u{e35}\u{e48}เก\u{e47}บผล และฐานข\u{e49}อม\u{e39}ล แล\u{e49}วกดเร\u{e34}\u{e48}มแปลง"), CONTROL_SUBHEADING, font);
        win::set_css(subheading, "hint", "subheading");
        layout.add(subheading, Item { bounds: Rect::new(24, 52, 712, 22), dock: Dock::None, anchor: Anchor { left: true, top: true, right: true, bottom: false } });
        let pages = controls::tabs(hwnd, CONTROL_PAGES, font, &[t("Settings"), t("Convert")]);
        win::set_css(pages, "", "pages");
        win::set_held(pages, true);
        layout.add(pages, Item { bounds: Rect::new(24, 80, 712, 30), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let from_box = controls::group(hwnd, t("1  ต\u{e49}นทาง"), CONTROL_FROM_BOX, font);
        win::set_css(from_box, "card", "from_box");
        layout.add(from_box, Item { bounds: Rect::new(24, 86, 712, 150), dock: Dock::None, anchor: Anchor { left: true, top: true, right: true, bottom: false } });
        let language_label = win::label(hwnd, t("ภาษา"), CONTROL_LANGUAGE_LABEL, font);
        win::set_css(language_label, "", "language_label");
        layout.add(language_label, Item { bounds: Rect::new(44, 116, 90, 24), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let language = win::combo_with(hwnd, CONTROL_LANGUAGE, font, &[t("ให\u{e49}โปรแกรมด\u{e39}ให\u{e49}"), t("PHP"), t("TypeScript (กำล\u{e31}งมา)")], false);
        win::set_css(language, "", "language");
        layout.add(language, Item { bounds: Rect::new(140, 114, 260, 26), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let from_label = win::label(hwnd, t("โฟลเดอร\u{e4c}"), CONTROL_FROM_LABEL, font);
        win::set_css(from_label, "", "from_label");
        layout.add(from_label, Item { bounds: Rect::new(44, 152, 90, 24), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let from_folder = win::edit(hwnd, "", CONTROL_FROM_FOLDER, font, false);
        win::set_css(from_folder, "", "from_folder");
        layout.add(from_folder, Item { bounds: Rect::new(140, 150, 470, 26), dock: Dock::None, anchor: Anchor { left: true, top: true, right: true, bottom: false } });
        let from_browse = win::button(hwnd, t("เล\u{e37}อก..."), CONTROL_FROM_BROWSE, font, false);
        win::set_css(from_browse, "", "from_browse");
        layout.add(from_browse, Item { bounds: Rect::new(620, 150, 96, 26), dock: Dock::None, anchor: Anchor { left: false, top: true, right: true, bottom: false } });
        let from_note = win::label(hwnd, t("ย\u{e31}งไม\u{e48}ได\u{e49}เล\u{e37}อกโฟลเดอร\u{e4c}ของเว\u{e47}บ"), CONTROL_FROM_NOTE, font);
        win::set_css(from_note, "hint", "from_note");
        layout.add(from_note, Item { bounds: Rect::new(140, 186, 576, 40), dock: Dock::None, anchor: Anchor { left: true, top: true, right: true, bottom: false } });
        let to_box = controls::group(hwnd, t("2  ปลายทาง"), CONTROL_TO_BOX, font);
        win::set_css(to_box, "card", "to_box");
        layout.add(to_box, Item { bounds: Rect::new(24, 248, 712, 104), dock: Dock::None, anchor: Anchor { left: true, top: true, right: true, bottom: false } });
        let to_label = win::label(hwnd, t("โฟลเดอร\u{e4c}"), CONTROL_TO_LABEL, font);
        win::set_css(to_label, "", "to_label");
        layout.add(to_label, Item { bounds: Rect::new(44, 280, 90, 24), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let to_folder = win::edit(hwnd, "", CONTROL_TO_FOLDER, font, false);
        win::set_css(to_folder, "", "to_folder");
        layout.add(to_folder, Item { bounds: Rect::new(140, 278, 470, 26), dock: Dock::None, anchor: Anchor { left: true, top: true, right: true, bottom: false } });
        let to_browse = win::button(hwnd, t("เล\u{e37}อก..."), CONTROL_TO_BROWSE, font, false);
        win::set_css(to_browse, "", "to_browse");
        layout.add(to_browse, Item { bounds: Rect::new(620, 278, 96, 26), dock: Dock::None, anchor: Anchor { left: false, top: true, right: true, bottom: false } });
        let to_note = win::label(hwnd, t("โปรแกรมจะเสนอให\u{e49}เม\u{e37}\u{e48}อเล\u{e37}อกต\u{e49}นทาง"), CONTROL_TO_NOTE, font);
        win::set_css(to_note, "hint", "to_note");
        layout.add(to_note, Item { bounds: Rect::new(140, 312, 576, 30), dock: Dock::None, anchor: Anchor { left: true, top: true, right: true, bottom: false } });
        let db_box = controls::group(hwnd, t("3  ฐานข\u{e49}อม\u{e39}ล"), CONTROL_DB_BOX, font);
        win::set_css(db_box, "card", "db_box");
        layout.add(db_box, Item { bounds: Rect::new(24, 364, 712, 196), dock: Dock::None, anchor: Anchor { left: true, top: true, right: true, bottom: false } });
        let db_keep = win::radio(hwnd, t("ใช\u{e49}ฐานเด\u{e34}ม (MySQL, MariaDB)"), CONTROL_DB_KEEP, font, 1, true);
        win::set_css(db_keep, "", "db_keep");
        layout.add(db_keep, Item { bounds: Rect::new(44, 392, 230, 24), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let db_move = win::radio(hwnd, t("ย\u{e49}ายเข\u{e49}าฐานข\u{e49}อม\u{e39}ลไผ\u{e48}"), CONTROL_DB_MOVE, font, 1, false);
        win::set_css(db_move, "", "db_move");
        layout.add(db_move, Item { bounds: Rect::new(284, 392, 200, 24), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let db_none = win::radio(hwnd, t("ย\u{e31}งไม\u{e48}ต\u{e48}อ"), CONTROL_DB_NONE, font, 1, false);
        win::set_css(db_none, "", "db_none");
        layout.add(db_none, Item { bounds: Rect::new(494, 392, 150, 24), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let host_label = win::label(hwnd, t("เคร\u{e37}\u{e48}อง"), CONTROL_HOST_LABEL, font);
        win::set_css(host_label, "", "host_label");
        layout.add(host_label, Item { bounds: Rect::new(44, 428, 90, 24), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let db_host = win::edit(hwnd, "127.0.0.1", CONTROL_DB_HOST, font, false);
        win::set_css(db_host, "", "db_host");
        layout.add(db_host, Item { bounds: Rect::new(140, 426, 250, 26), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let port_label = win::label(hwnd, t("พอร\u{e4c}ต"), CONTROL_PORT_LABEL, font);
        win::set_css(port_label, "", "port_label");
        layout.add(port_label, Item { bounds: Rect::new(410, 428, 60, 24), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let db_port = win::edit(hwnd, "3306", CONTROL_DB_PORT, font, false);
        win::set_css(db_port, "", "db_port");
        layout.add(db_port, Item { bounds: Rect::new(474, 426, 80, 26), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let name_label = win::label(hwnd, t("ช\u{e37}\u{e48}อฐาน"), CONTROL_NAME_LABEL, font);
        win::set_css(name_label, "", "name_label");
        layout.add(name_label, Item { bounds: Rect::new(44, 462, 90, 24), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let db_name = win::edit(hwnd, "", CONTROL_DB_NAME, font, false);
        win::set_css(db_name, "", "db_name");
        layout.add(db_name, Item { bounds: Rect::new(140, 460, 250, 26), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let user_label = win::label(hwnd, t("ผ\u{e39}\u{e49}ใช\u{e49}"), CONTROL_USER_LABEL, font);
        win::set_css(user_label, "", "user_label");
        layout.add(user_label, Item { bounds: Rect::new(44, 496, 90, 24), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let db_user = win::edit(hwnd, "", CONTROL_DB_USER, font, false);
        win::set_css(db_user, "", "db_user");
        layout.add(db_user, Item { bounds: Rect::new(140, 494, 250, 26), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let pass_label = win::label(hwnd, t("รห\u{e31}สผ\u{e48}าน"), CONTROL_PASS_LABEL, font);
        win::set_css(pass_label, "", "pass_label");
        layout.add(pass_label, Item { bounds: Rect::new(410, 496, 60, 24), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let db_pass = win::edit(hwnd, "", CONTROL_DB_PASS, font, true);
        win::set_css(db_pass, "", "db_pass");
        layout.add(db_pass, Item { bounds: Rect::new(474, 494, 242, 26), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let db_test = win::button(hwnd, t("ทดสอบ"), CONTROL_DB_TEST, font, false);
        win::set_css(db_test, "", "db_test");
        layout.add(db_test, Item { bounds: Rect::new(620, 426, 96, 26), dock: Dock::None, anchor: Anchor { left: false, top: true, right: true, bottom: false } });
        let db_note = win::label(hwnd, t("รห\u{e31}สผ\u{e48}านใช\u{e49}ตอนแปลงเท\u{e48}าน\u{e31}\u{e49}น ไม\u{e48}เข\u{e35}ยนลงไฟล\u{e4c}ใด"), CONTROL_DB_NOTE, font);
        win::set_css(db_note, "hint", "db_note");
        layout.add(db_note, Item { bounds: Rect::new(140, 528, 576, 24), dock: Dock::None, anchor: Anchor { left: true, top: true, right: true, bottom: false } });
        let ready_note = win::label(hwnd, t("ย\u{e31}งขาด: โฟลเดอร\u{e4c}ต\u{e49}นทาง"), CONTROL_READY_NOTE, font);
        win::set_css(ready_note, "hint", "ready_note");
        layout.add(ready_note, Item { bounds: Rect::new(24, 580, 560, 28), dock: Dock::None, anchor: Anchor { left: true, top: false, right: true, bottom: true } });
        let start = win::button(hwnd, t("เร\u{e34}\u{e48}มแปลง"), CONTROL_START, font, false);
        win::set_css(start, "primary", "start");
        win::enable(start, false);
        layout.add(start, Item { bounds: Rect::new(600, 576, 136, 34), dock: Dock::None, anchor: Anchor { left: false, top: false, right: true, bottom: true } });
        let steps = win::label(hwnd, t("1 ต\u{e31}\u{e49}งค\u{e48}า  ›  2 ตรวจและแปลง  ›  3 ลองร\u{e31}น  ›  4 ผล"), CONTROL_STEPS, font);
        win::set_css(steps, "hint", "steps");
        win::show_on_page(steps, false);
        layout.add(steps, Item { bounds: Rect::new(24, 86, 712, 22), dock: Dock::None, anchor: Anchor { left: true, top: true, right: true, bottom: false } });
        let files_stat = win::label(hwnd, t("-"), CONTROL_FILES_STAT, font);
        win::set_css(files_stat, "stat", "files_stat");
        win::show_on_page(files_stat, false);
        layout.add(files_stat, Item { bounds: Rect::new(24, 116, 170, 40), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let lines_stat = win::label(hwnd, t("-"), CONTROL_LINES_STAT, font);
        win::set_css(lines_stat, "stat", "lines_stat");
        win::show_on_page(lines_stat, false);
        layout.add(lines_stat, Item { bounds: Rect::new(204, 116, 170, 40), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let bad_stat = win::label(hwnd, t("-"), CONTROL_BAD_STAT, font);
        win::set_css(bad_stat, "stat", "bad_stat");
        win::show_on_page(bad_stat, false);
        layout.add(bad_stat, Item { bounds: Rect::new(384, 116, 170, 40), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let hard_stat = win::label(hwnd, t("-"), CONTROL_HARD_STAT, font);
        win::set_css(hard_stat, "stat", "hard_stat");
        win::show_on_page(hard_stat, false);
        layout.add(hard_stat, Item { bounds: Rect::new(564, 116, 172, 40), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let files_caption = win::label(hwnd, t("ไฟล\u{e4c} PHP"), CONTROL_FILES_CAPTION, font);
        win::set_css(files_caption, "hint", "files_caption");
        win::show_on_page(files_caption, false);
        layout.add(files_caption, Item { bounds: Rect::new(24, 156, 170, 22), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let lines_caption = win::label(hwnd, t("บรรท\u{e31}ด"), CONTROL_LINES_CAPTION, font);
        win::set_css(lines_caption, "hint", "lines_caption");
        win::show_on_page(lines_caption, false);
        layout.add(lines_caption, Item { bounds: Rect::new(204, 156, 170, 22), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let bad_caption = win::label(hwnd, t("อ\u{e48}านไม\u{e48}ได\u{e49}"), CONTROL_BAD_CAPTION, font);
        win::set_css(bad_caption, "hint", "bad_caption");
        win::show_on_page(bad_caption, false);
        layout.add(bad_caption, Item { bounds: Rect::new(384, 156, 170, 22), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let hard_caption = win::label(hwnd, t("จ\u{e38}ดน\u{e35}\u{e49}ต\u{e49}องด\u{e39}"), CONTROL_HARD_CAPTION, font);
        win::set_css(hard_caption, "hint", "hard_caption");
        win::show_on_page(hard_caption, false);
        layout.add(hard_caption, Item { bounds: Rect::new(564, 156, 172, 22), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let work = win::progress(hwnd, CONTROL_WORK, 0, 100, 0);
        win::set_css(work, "", "work");
        win::show_on_page(work, false);
        layout.add(work, Item { bounds: Rect::new(24, 188, 712, 8), dock: Dock::None, anchor: Anchor { left: true, top: true, right: true, bottom: false } });
        let work_note = win::label(hwnd, t("กำล\u{e31}งเตร\u{e35}ยม..."), CONTROL_WORK_NOTE, font);
        win::set_css(work_note, "", "work_note");
        win::show_on_page(work_note, false);
        layout.add(work_note, Item { bounds: Rect::new(24, 202, 712, 22), dock: Dock::None, anchor: Anchor { left: true, top: true, right: true, bottom: false } });
        let files = phai_ui::grid::grid(hwnd, CONTROL_FILES, font, &[(t("สถานะ"), 110), (t("ไฟล\u{e4c}"), 300), (t("บรรท\u{e31}ด"), 70), (t("ต\u{e49}องด\u{e39}"), 70), (t("class"), 60), (t("function"), 70)]);
        win::set_css(files, "", "files");
        phai_ui::props::alternate_row_color(files, "#f4f8f6");
        phai_ui::props::header_back_color(files, "#12855f");
        phai_ui::props::header_fore_color(files, "#ffffff");
        phai_ui::props::find_panel(files, "ctrl_f");
        phai_ui::grid::set_column(files, 0, phai_ui::grid::Column { rules: phai_ui::grid::rules(&["contains \"อ\u{e48}านไม\u{e48}ได\u{e49}\" back=#ffe4e4 fore=#b00020", "contains \"ต\u{e49}องด\u{e39}\" back=#fff4d6 fore=#8a5a00", "contains \"แปลงได\u{e49}\" fore=#12855f"]), ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(files, 2, phai_ui::grid::Column { align: phai_ui::grid::Align::Right, format: "n0".to_string(), ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(files, 3, phai_ui::grid::Column { align: phai_ui::grid::Align::Right, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(files, 4, phai_ui::grid::Column { align: phai_ui::grid::Align::Right, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(files, 5, phai_ui::grid::Column { align: phai_ui::grid::Align::Right, ..phai_ui::grid::Column::new() });
        win::show_on_page(files, false);
        layout.add(files, Item { bounds: Rect::new(24, 230, 712, 170), dock: Dock::None, anchor: Anchor { left: true, top: true, right: true, bottom: false } });
        let detail = win::label(hwnd, t("คล\u{e34}กไฟล\u{e4c}ในตารางเพ\u{e37}\u{e48}อด\u{e39}โค\u{e49}ดและจ\u{e38}ดท\u{e35}\u{e48}ต\u{e49}องด\u{e39}"), CONTROL_DETAIL, font);
        win::set_css(detail, "hint", "detail");
        win::show_on_page(detail, false);
        layout.add(detail, Item { bounds: Rect::new(24, 404, 600, 22), dock: Dock::None, anchor: Anchor { left: true, top: true, right: true, bottom: false } });
        let show_log = win::button(hwnd, t("บ\u{e31}นท\u{e36}ก"), CONTROL_SHOW_LOG, font, false);
        win::set_css(show_log, "", "show_log");
        win::show_on_page(show_log, false);
        layout.add(show_log, Item { bounds: Rect::new(636, 402, 100, 26), dock: Dock::None, anchor: Anchor { left: false, top: true, right: true, bottom: false } });
        let code = win::textarea_with(hwnd, "", CONTROL_CODE, font, true, "vertical");
        win::set_css(code, "", "code");
        win::set_held(code, true);
        win::show_on_page(code, false);
        layout.add(code, Item { bounds: Rect::new(24, 430, 712, 134), dock: Dock::None, anchor: Anchor { left: true, top: true, right: true, bottom: true } });
        let log = win::textarea_with(hwnd, "", CONTROL_LOG, font, true, "vertical");
        win::set_css(log, "", "log");
        win::show_on_page(log, false);
        layout.add(log, Item { bounds: Rect::new(24, 430, 712, 134), dock: Dock::None, anchor: Anchor { left: true, top: true, right: true, bottom: true } });
        let back = win::button(hwnd, t("‹ กล\u{e31}บ"), CONTROL_BACK, font, false);
        win::set_css(back, "", "back");
        win::show_on_page(back, false);
        layout.add(back, Item { bounds: Rect::new(24, 576, 110, 34), dock: Dock::None, anchor: Anchor { left: true, top: false, right: false, bottom: true } });
        let stop = win::button(hwnd, t("หย\u{e38}ด"), CONTROL_STOP, font, false);
        win::set_css(stop, "", "stop");
        win::enable(stop, false);
        win::show_on_page(stop, false);
        layout.add(stop, Item { bounds: Rect::new(144, 576, 110, 34), dock: Dock::None, anchor: Anchor { left: true, top: false, right: false, bottom: true } });
        let open_out = win::button(hwnd, t("เป\u{e34}ดโฟลเดอร\u{e4c}ผล"), CONTROL_OPEN_OUT, font, false);
        win::set_css(open_out, "", "open_out");
        win::enable(open_out, false);
        win::show_on_page(open_out, false);
        layout.add(open_out, Item { bounds: Rect::new(304, 576, 150, 34), dock: Dock::None, anchor: Anchor { left: false, top: false, right: true, bottom: true } });
        let open_report = win::button(hwnd, t("เป\u{e34}ดรายงาน"), CONTROL_OPEN_REPORT, font, false);
        win::set_css(open_report, "", "open_report");
        win::enable(open_report, false);
        win::show_on_page(open_report, false);
        layout.add(open_report, Item { bounds: Rect::new(464, 576, 126, 34), dock: Dock::None, anchor: Anchor { left: false, top: false, right: true, bottom: true } });
        let next = win::button(hwnd, t("ลองร\u{e31}น ›"), CONTROL_NEXT, font, false);
        win::set_css(next, "primary", "next");
        win::enable(next, false);
        win::show_on_page(next, false);
        layout.add(next, Item { bounds: Rect::new(600, 576, 136, 34), dock: Dock::None, anchor: Anchor { left: false, top: false, right: true, bottom: true } });
        let pump = phai_ui::ctl::Timer::new(hwnd, CONTROL_PUMP, 100, false);
        MainWindowUi {
            hwnd,
            font,
            heading: phai_ui::ctl::Label(heading),
            subheading: phai_ui::ctl::Label(subheading),
            pages: phai_ui::ctl::TabControl(pages),
            from_box: phai_ui::ctl::GroupBox(from_box),
            language_label: phai_ui::ctl::Label(language_label),
            language: phai_ui::ctl::ComboBox(language),
            from_label: phai_ui::ctl::Label(from_label),
            from_folder: phai_ui::ctl::TextBox(from_folder),
            from_browse: phai_ui::ctl::Button(from_browse),
            from_note: phai_ui::ctl::Label(from_note),
            to_box: phai_ui::ctl::GroupBox(to_box),
            to_label: phai_ui::ctl::Label(to_label),
            to_folder: phai_ui::ctl::TextBox(to_folder),
            to_browse: phai_ui::ctl::Button(to_browse),
            to_note: phai_ui::ctl::Label(to_note),
            db_box: phai_ui::ctl::GroupBox(db_box),
            db_keep: phai_ui::ctl::RadioButton(db_keep),
            db_move: phai_ui::ctl::RadioButton(db_move),
            db_none: phai_ui::ctl::RadioButton(db_none),
            host_label: phai_ui::ctl::Label(host_label),
            db_host: phai_ui::ctl::TextBox(db_host),
            port_label: phai_ui::ctl::Label(port_label),
            db_port: phai_ui::ctl::TextBox(db_port),
            name_label: phai_ui::ctl::Label(name_label),
            db_name: phai_ui::ctl::TextBox(db_name),
            user_label: phai_ui::ctl::Label(user_label),
            db_user: phai_ui::ctl::TextBox(db_user),
            pass_label: phai_ui::ctl::Label(pass_label),
            db_pass: phai_ui::ctl::TextBox(db_pass),
            db_test: phai_ui::ctl::Button(db_test),
            db_note: phai_ui::ctl::Label(db_note),
            ready_note: phai_ui::ctl::Label(ready_note),
            start: phai_ui::ctl::Button(start),
            steps: phai_ui::ctl::Label(steps),
            files_stat: phai_ui::ctl::Label(files_stat),
            lines_stat: phai_ui::ctl::Label(lines_stat),
            bad_stat: phai_ui::ctl::Label(bad_stat),
            hard_stat: phai_ui::ctl::Label(hard_stat),
            files_caption: phai_ui::ctl::Label(files_caption),
            lines_caption: phai_ui::ctl::Label(lines_caption),
            bad_caption: phai_ui::ctl::Label(bad_caption),
            hard_caption: phai_ui::ctl::Label(hard_caption),
            work: phai_ui::ctl::ProgressBar(work),
            work_note: phai_ui::ctl::Label(work_note),
            files: phai_ui::ctl::Grid(files),
            detail: phai_ui::ctl::Label(detail),
            show_log: phai_ui::ctl::Button(show_log),
            code: phai_ui::ctl::TextBox(code),
            log: phai_ui::ctl::TextBox(log),
            back: phai_ui::ctl::Button(back),
            stop: phai_ui::ctl::Button(stop),
            open_out: phai_ui::ctl::Button(open_out),
            open_report: phai_ui::ctl::Button(open_report),
            next: phai_ui::ctl::Button(next),
            pump,
            layout,
        }
    }

    /// Closes the window, as its close box would - its FormClosing comes first.
    ///
    /// ไทย: ปิดหน้าต่าง เหมือนกดปุ่มปิด - FormClosing ทำงานก่อน
    /// Example: `ui.close();`
    pub fn close(&self) {
        unsafe {
            let _ = wm::PostMessageW(Some(self.hwnd), wm::WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }

    /// Hides the window; the program keeps running and `ui.show_window()` brings it back.
    ///
    /// ไทย: ซ่อนหน้าต่าง โปรแกรมยังทำงานอยู่ ui.show_window() เรียกกลับมาได้
    /// Example: `ui.hide();`
    pub fn hide(&self) {
        win::show(self.hwnd, false);
    }

    /// Shows the window again after `ui.hide()`.
    ///
    /// ไทย: แสดงหน้าต่างอีกครั้งหลัง ui.hide()
    /// Example: `ui.show_window();`
    pub fn show_window(&self) {
        win::show(self.hwnd, true);
    }

    /// Brings the window to the front, the keyboard on it.
    ///
    /// ไทย: ยกหน้าต่างขึ้นมาข้างหน้า ให้แป้นพิมพ์อยู่ที่มัน
    /// Example: `ui.activate();`
    pub fn activate(&self) {
        unsafe {
            let _ = wm::SetForegroundWindow(self.hwnd);
        }
    }

    /// A message box with the buttons and the icon you choose, its title `caption`; the button
    /// pressed comes back - DialogResult::Yes, No, Ok, Cancel... For a plain notice `ui.alert` is
    /// shorter, for Yes or No `ui.confirm`.
    ///
    /// ไทย: กล่องข้อความที่เลือกปุ่มและไอคอนเองได้ หัวเรื่องคือ caption ได้ปุ่มที่ถูกกดกลับมา (DialogResult::Yes, No, Ok, Cancel...) - แค่แจ้งเฉย ๆ ใช้ ui.alert สั้นกว่า ถามใช่/ไม่ใช่ใช้ ui.confirm
    /// Example: `if ui.message_box("Delete it?", "Files", MessageBoxButtons::YesNo, MessageBoxIcon::Question) == DialogResult::Yes { ... }`
    pub fn message_box(&self, text: &str, caption: &str, buttons: phai_ui::form::MessageBoxButtons, icon: phai_ui::form::MessageBoxIcon) -> phai_ui::form::DialogResult {
        phai_ui::form::message_box(self.hwnd, text, caption, buttons, icon)
    }

    /// Shows a message with an OK button and waits until it is pressed; the title is the
    /// window's - as JavaScript's alert.
    ///
    /// ไทย: แสดงข้อความพร้อมปุ่ม OK แล้วรอจนกด หัวเรื่องเป็นชื่อหน้าต่าง - เหมือน alert ของ JavaScript
    /// Example: `ui.alert("Saved");`
    pub fn alert(&self, text: &str) {
        phai_ui::form::message_box(self.hwnd, text, &self.title(), phai_ui::form::MessageBoxButtons::Ok, phai_ui::form::MessageBoxIcon::Information);
    }

    /// Asks a question with Yes and No buttons: `true` when Yes is pressed - as JavaScript's
    /// confirm.
    ///
    /// ไทย: ถามคำถามที่มีปุ่ม Yes กับ No ได้ true เมื่อกด Yes - เหมือน confirm ของ JavaScript
    /// Example: `if ui.confirm("Delete it?") { ... }`
    pub fn confirm(&self, text: &str) -> bool {
        phai_ui::form::message_box(self.hwnd, text, &self.title(), phai_ui::form::MessageBoxButtons::YesNo, phai_ui::form::MessageBoxIcon::Question) == phai_ui::form::DialogResult::Yes
    }

    /// Asks for words in a small window with a box to type in: what was typed, or `None` when
    /// Cancel is pressed; `default` is in the box at first - as JavaScript's prompt.
    ///
    /// ไทย: ถามให้พิมพ์ในหน้าต่างเล็ก ได้สิ่งที่พิมพ์ หรือ None เมื่อกด Cancel - default คือคำที่ใส่ไว้ให้ก่อน เหมือน prompt ของ JavaScript
    /// Example: `if let Some(name) = ui.prompt("Your name?", "") { ui.alert(&name); }`
    pub fn prompt(&self, prompt: &str, default: &str) -> Option<String> {
        phai_ui::dialogs::ask_fields(Some(self.hwnd), &self.title(), &[phai_ui::dialogs::Field::Text(prompt, default)]).and_then(|a| a.into_iter().next())
    }

    /// Lets the user choose a file to open: its path, or `None` when Cancel is pressed. The
    /// filter is name|pattern - empty for every file.
    ///
    /// ไทย: ให้ผู้ใช้เลือกไฟล์ที่จะเปิด ได้ที่อยู่ไฟล์ หรือ None เมื่อกด Cancel - filter เขียนแบบ ชื่อ|รูปแบบ ว่างไว้คือทุกไฟล์
    /// Example: `if let Some(path) = ui.open_file("Text files|*.txt") { ... }`
    pub fn open_file(&self, filter: &str) -> Option<std::path::PathBuf> {
        phai_ui::components::OpenFileDialog::new(self.hwnd, "", filter, "", "", false).show_dialog()
    }

    /// Lets the user choose where to save a file: its path, or `None` when Cancel is pressed;
    /// `name` is the file name offered at first.
    ///
    /// ไทย: ให้ผู้ใช้เลือกว่าจะบันทึกไฟล์ที่ไหน ได้ที่อยู่ไฟล์ หรือ None เมื่อกด Cancel - name คือชื่อไฟล์ที่เสนอให้ก่อน
    /// Example: `if let Some(path) = ui.save_file("Text files|*.txt", "notes.txt") { ... }`
    pub fn save_file(&self, filter: &str, name: &str) -> Option<std::path::PathBuf> {
        phai_ui::components::SaveFileDialog::new(self.hwnd, "", filter, "", "").show_dialog_named(name)
    }

    /// Lets the user choose a folder: its path, or `None` when Cancel is pressed.
    ///
    /// ไทย: ให้ผู้ใช้เลือกโฟลเดอร์ ได้ที่อยู่โฟลเดอร์ หรือ None เมื่อกด Cancel
    /// Example: `if let Some(folder) = ui.choose_folder() { ... }`
    pub fn choose_folder(&self) -> Option<std::path::PathBuf> {
        phai_ui::components::FolderBrowserDialog::new(self.hwnd, "", "").show_dialog()
    }

    /// Moves the window to the middle of the screen.
    ///
    /// ไทย: ย้ายหน้าต่างไปกลางจอ
    /// Example: `ui.center_to_screen();`
    pub fn center_to_screen(&self) {
        win::center_on_screen(self.hwnd);
    }

    /// The words in the window's title bar.
    ///
    /// ไทย: ข้อความบนแถบชื่อหน้าต่าง
    /// Example: `let t = ui.title();`
    pub fn title(&self) -> String {
        win::text_of(self.hwnd)
    }

    /// Changes the words in the window's title bar.
    ///
    /// ไทย: เปลี่ยนข้อความบนแถบชื่อหน้าต่าง
    /// Example: `ui.set_title("Score book - 2026");`
    pub fn set_title(&self, s: &str) {
        win::set_text(self.hwnd, s);
    }

    /// A handle other threads use to run work on this window's thread - [`Self::begin_invoke`].
    pub fn invoker(&self) -> phai_ui::invoke::Invoker {
        phai_ui::invoke::Invoker::new(self.hwnd)
    }

    /// From any thread: `f` runs on the window's thread with the program's MainWindow and the
    /// controls, soon; returns at once - WinForms' BeginInvoke. `false` when the window is gone.
    pub fn begin_invoke<E: MainWindowEvents + 'static>(inv: phai_ui::invoke::Invoker, f: impl FnOnce(&mut E, &MainWindowUi) + Send + 'static) -> bool {
        inv.post(Box::new(move |e, ui| {
            if let (Some(e), Some(ui)) = (e.downcast_mut::<E>(), ui.downcast_ref::<MainWindowUi>()) {
                f(e, ui);
            }
        }))
    }

    /// As [`Self::begin_invoke`], waiting until `f` has run - WinForms' Invoke.
    pub fn invoke<E: MainWindowEvents + 'static>(inv: phai_ui::invoke::Invoker, f: impl FnOnce(&mut E, &MainWindowUi) + Send + 'static) {
        inv.send(Box::new(move |e, ui| {
            if let (Some(e), Some(ui)) = (e.downcast_mut::<E>(), ui.downcast_ref::<MainWindowUi>()) {
                f(e, ui);
            }
        }))
    }

    /// Every word again in the language now chosen - after `phai_ui::text::set_thai`.
    pub fn relabel(&self) {
        win::set_text(self.hwnd, t("แปลงโค\u{e49}ดไผ\u{e48} · Phai Converter"));
        win::set_text(self.heading, t("แปลงโค\u{e49}ดไผ\u{e48} · Phai Converter"));
        win::set_text(self.subheading, t("เล\u{e37}อกเว\u{e47}บต\u{e49}นทาง ท\u{e35}\u{e48}เก\u{e47}บผล และฐานข\u{e49}อม\u{e39}ล แล\u{e49}วกดเร\u{e34}\u{e48}มแปลง"));
        controls::tabs_relabel(self.pages.hwnd(), &[t("Settings"), t("Convert")]);
        win::set_text(self.from_box, t("1  ต\u{e49}นทาง"));
        win::set_text(self.language_label, t("ภาษา"));
        win::set_text(self.from_label, t("โฟลเดอร\u{e4c}"));
        win::set_text(self.from_browse, t("เล\u{e37}อก..."));
        win::set_text(self.from_note, t("ย\u{e31}งไม\u{e48}ได\u{e49}เล\u{e37}อกโฟลเดอร\u{e4c}ของเว\u{e47}บ"));
        win::set_text(self.to_box, t("2  ปลายทาง"));
        win::set_text(self.to_label, t("โฟลเดอร\u{e4c}"));
        win::set_text(self.to_browse, t("เล\u{e37}อก..."));
        win::set_text(self.to_note, t("โปรแกรมจะเสนอให\u{e49}เม\u{e37}\u{e48}อเล\u{e37}อกต\u{e49}นทาง"));
        win::set_text(self.db_box, t("3  ฐานข\u{e49}อม\u{e39}ล"));
        win::set_text(self.db_keep, t("ใช\u{e49}ฐานเด\u{e34}ม (MySQL, MariaDB)"));
        win::set_text(self.db_move, t("ย\u{e49}ายเข\u{e49}าฐานข\u{e49}อม\u{e39}ลไผ\u{e48}"));
        win::set_text(self.db_none, t("ย\u{e31}งไม\u{e48}ต\u{e48}อ"));
        win::set_text(self.host_label, t("เคร\u{e37}\u{e48}อง"));
        win::set_text(self.port_label, t("พอร\u{e4c}ต"));
        win::set_text(self.name_label, t("ช\u{e37}\u{e48}อฐาน"));
        win::set_text(self.user_label, t("ผ\u{e39}\u{e49}ใช\u{e49}"));
        win::set_text(self.pass_label, t("รห\u{e31}สผ\u{e48}าน"));
        win::set_text(self.db_test, t("ทดสอบ"));
        win::set_text(self.db_note, t("รห\u{e31}สผ\u{e48}านใช\u{e49}ตอนแปลงเท\u{e48}าน\u{e31}\u{e49}น ไม\u{e48}เข\u{e35}ยนลงไฟล\u{e4c}ใด"));
        win::set_text(self.ready_note, t("ย\u{e31}งขาด: โฟลเดอร\u{e4c}ต\u{e49}นทาง"));
        win::set_text(self.start, t("เร\u{e34}\u{e48}มแปลง"));
        win::set_text(self.steps, t("1 ต\u{e31}\u{e49}งค\u{e48}า  ›  2 ตรวจและแปลง  ›  3 ลองร\u{e31}น  ›  4 ผล"));
        win::set_text(self.files_stat, t("-"));
        win::set_text(self.lines_stat, t("-"));
        win::set_text(self.bad_stat, t("-"));
        win::set_text(self.hard_stat, t("-"));
        win::set_text(self.files_caption, t("ไฟล\u{e4c} PHP"));
        win::set_text(self.lines_caption, t("บรรท\u{e31}ด"));
        win::set_text(self.bad_caption, t("อ\u{e48}านไม\u{e48}ได\u{e49}"));
        win::set_text(self.hard_caption, t("จ\u{e38}ดน\u{e35}\u{e49}ต\u{e49}องด\u{e39}"));
        win::set_text(self.work_note, t("กำล\u{e31}งเตร\u{e35}ยม..."));
        win::set_text(self.detail, t("คล\u{e34}กไฟล\u{e4c}ในตารางเพ\u{e37}\u{e48}อด\u{e39}โค\u{e49}ดและจ\u{e38}ดท\u{e35}\u{e48}ต\u{e49}องด\u{e39}"));
        win::set_text(self.show_log, t("บ\u{e31}นท\u{e36}ก"));
        win::set_text(self.back, t("‹ กล\u{e31}บ"));
        win::set_text(self.stop, t("หย\u{e38}ด"));
        win::set_text(self.open_out, t("เป\u{e34}ดโฟลเดอร\u{e4c}ผล"));
        win::set_text(self.open_report, t("เป\u{e34}ดรายงาน"));
        win::set_text(self.next, t("ลองร\u{e31}น ›"));
    }

    /// Shows the controls of pages's chosen page and hides its others.
    /// Drawn once when all have changed, so the page does not flicker.
    fn show_page(&self, page: usize) {
        win::without_flicker(self.hwnd, || {
            win::show_on_page(self.from_box, page == 0);
            win::show_on_page(self.language_label, page == 0);
            win::show_on_page(self.language, page == 0);
            win::show_on_page(self.from_label, page == 0);
            win::show_on_page(self.from_folder, page == 0);
            win::show_on_page(self.from_browse, page == 0);
            win::show_on_page(self.from_note, page == 0);
            win::show_on_page(self.to_box, page == 0);
            win::show_on_page(self.to_label, page == 0);
            win::show_on_page(self.to_folder, page == 0);
            win::show_on_page(self.to_browse, page == 0);
            win::show_on_page(self.to_note, page == 0);
            win::show_on_page(self.db_box, page == 0);
            win::show_on_page(self.db_keep, page == 0);
            win::show_on_page(self.db_move, page == 0);
            win::show_on_page(self.db_none, page == 0);
            win::show_on_page(self.host_label, page == 0);
            win::show_on_page(self.db_host, page == 0);
            win::show_on_page(self.port_label, page == 0);
            win::show_on_page(self.db_port, page == 0);
            win::show_on_page(self.name_label, page == 0);
            win::show_on_page(self.db_name, page == 0);
            win::show_on_page(self.user_label, page == 0);
            win::show_on_page(self.db_user, page == 0);
            win::show_on_page(self.pass_label, page == 0);
            win::show_on_page(self.db_pass, page == 0);
            win::show_on_page(self.db_test, page == 0);
            win::show_on_page(self.db_note, page == 0);
            win::show_on_page(self.ready_note, page == 0);
            win::show_on_page(self.start, page == 0);
            win::show_on_page(self.steps, page == 1);
            win::show_on_page(self.files_stat, page == 1);
            win::show_on_page(self.lines_stat, page == 1);
            win::show_on_page(self.bad_stat, page == 1);
            win::show_on_page(self.hard_stat, page == 1);
            win::show_on_page(self.files_caption, page == 1);
            win::show_on_page(self.lines_caption, page == 1);
            win::show_on_page(self.bad_caption, page == 1);
            win::show_on_page(self.hard_caption, page == 1);
            win::show_on_page(self.work, page == 1);
            win::show_on_page(self.work_note, page == 1);
            win::show_on_page(self.files, page == 1);
            win::show_on_page(self.detail, page == 1);
            win::show_on_page(self.show_log, page == 1);
            win::show_on_page(self.code, page == 1);
            win::show_on_page(self.log, page == 1);
            win::show_on_page(self.back, page == 1);
            win::show_on_page(self.stop, page == 1);
            win::show_on_page(self.open_out, page == 1);
            win::show_on_page(self.open_report, page == 1);
            win::show_on_page(self.next, page == 1);
        });
    }
}

extern "system" fn proc_<E: MainWindowEvents + 'static>(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if msg == wm::WM_GETMINMAXINFO {
        phai_ui::form::min_max(hwnd, l, Some((640, 600)), None, false);
        return LRESULT(0);
    }
    let Some(host) = (unsafe { win::state::<Host<E>>(hwnd) }) else { return win::def(hwnd, msg, w, l) };
    match msg {
        wm::WM_SIZE => {
            host.ui.layout.apply(hwnd);
            LRESULT(0)
        }
        wm::WM_COMMAND => {
            let (id, code) = (win::loword(w.0) as i32, win::hiword(w.0));
            let Host { ui, events, .. } = host;
            match id {
                CONTROL_PAGES => { ui.show_page(code as usize); }
                CONTROL_LANGUAGE if code == 1 => events.language_changed(ui), // CBN_SELCHANGE
                CONTROL_FROM_FOLDER if code == 0x0300 => events.from_changed(ui), // EN_CHANGE, win::VALUE_CHANGED
                CONTROL_FROM_BROWSE if code == 0 => events.from_browse_clicked(ui),
                CONTROL_TO_FOLDER if code == 0x0300 => events.to_changed(ui), // EN_CHANGE, win::VALUE_CHANGED
                CONTROL_TO_BROWSE if code == 0 => events.to_browse_clicked(ui),
                CONTROL_DB_KEEP if code == 0 => events.db_kind_changed(ui),
                CONTROL_DB_MOVE if code == 0 => events.db_kind_changed(ui),
                CONTROL_DB_NONE if code == 0 => events.db_kind_changed(ui),
                CONTROL_DB_HOST if code == 0x0300 => events.db_changed(ui), // EN_CHANGE, win::VALUE_CHANGED
                CONTROL_DB_PORT if code == 0x0300 => events.db_changed(ui), // EN_CHANGE, win::VALUE_CHANGED
                CONTROL_DB_NAME if code == 0x0300 => events.db_changed(ui), // EN_CHANGE, win::VALUE_CHANGED
                CONTROL_DB_USER if code == 0x0300 => events.db_changed(ui), // EN_CHANGE, win::VALUE_CHANGED
                CONTROL_DB_PASS if code == 0x0300 => events.db_changed(ui), // EN_CHANGE, win::VALUE_CHANGED
                CONTROL_DB_TEST if code == 0 => events.db_test_clicked(ui),
                CONTROL_START if code == 0 => events.start_clicked(ui),
                CONTROL_SHOW_LOG if code == 0 => events.show_log_clicked(ui),
                CONTROL_BACK if code == 0 => events.back_clicked(ui),
                CONTROL_STOP if code == 0 => events.stop_clicked(ui),
                CONTROL_OPEN_OUT if code == 0 => events.open_out_clicked(ui),
                CONTROL_OPEN_REPORT if code == 0 => events.open_report_clicked(ui),
                CONTROL_NEXT if code == 0 => events.next_clicked(ui),
                _ => {}
            }
            LRESULT(0)
        }
        wm::WM_TIMER => {
            let Host { ui, events, .. } = host;
            match w.0 as i32 {
                CONTROL_PUMP => events.pump_ticked(ui),
                _ => {}
            }
            LRESULT(0)
        }
        wm::WM_NOTIFY => {
            use windows::Win32::UI::Controls as cc;
            let hdr = unsafe { &*(l.0 as *const cc::NMHDR) };
            let Host { ui, events, .. } = host;
            if hdr.idFrom == CONTROL_FILES as usize && hdr.code == cc::LVN_ITEMCHANGED {
                let it = unsafe { &*(l.0 as *const cc::NMLISTVIEW) };
                if it.uNewState & cc::LVIS_SELECTED.0 != 0 && it.uOldState & cc::LVIS_SELECTED.0 == 0 {
                    events.file_chosen(ui);
                }
            }
            win::def(hwnd, msg, w, l)
        }
        phai_ui::invoke::WM_INVOKE => {
            // Work handed over from another thread (begin_invoke, invoke).
            LRESULT(unsafe { phai_ui::invoke::run(l, &mut host.events, &host.ui) })
        }
        0x02E0 => {
            // WM_DPICHANGED: the window, its font and its icons at the new scale.
            let r = unsafe { &*(l.0 as *const RECT) };
            unsafe {
                let _ = wm::SetWindowPos(hwnd, None, r.left, r.top, r.right - r.left, r.bottom - r.top, wm::SWP_NOZORDER | wm::SWP_NOACTIVATE);
                let _ = Gdi::DeleteObject(host.ui.font.into());
            }
            host.ui.font = win::font(hwnd, 0, false);
            win::set_font_all(hwnd, host.ui.font);
            win::retheme(hwnd);
            host.ui.layout.apply(hwnd);
            LRESULT(0)
        }
        wm::WM_DESTROY => {
            host.events.closed(&host.ui);
            // The program ends with its main window; a window shown over another only closes.
            if host.main {
                unsafe { wm::PostQuitMessage(0) };
            }
            LRESULT(0)
        }
        wm::WM_NCDESTROY => {
            if let Some(host) = unsafe { win::take_state::<Host<E>>(hwnd) } {
                unsafe {
                    let _ = Gdi::DeleteObject(host.ui.font.into());
                }
                // Given back to show_dialog_for, when it asked.
                phai_ui::form::keep(hwnd, Box::new(host.events));
            }
            win::def(hwnd, msg, w, l)
        }
        _ => win::def(hwnd, msg, w, l),
    }
}
