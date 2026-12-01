#![windows_subsystem = "windows"]

use std::ffi::{c_void, OsStr, OsString};
use std::fs;
use std::mem::{size_of, zeroed};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};

type Bool = i32;
type Hwnd = *mut c_void;
type Hinstance = *mut c_void;
type Hicon = *mut c_void;
type Hcursor = *mut c_void;
type Hbrush = *mut c_void;
type Hmenu = *mut c_void;
type Wparam = usize;
type Lparam = isize;
type Lresult = isize;

const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
const WS_CHILD: u32 = 0x4000_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_TABSTOP: u32 = 0x0001_0000;
const WS_BORDER: u32 = 0x0080_0000;
const ES_AUTOHSCROLL: u32 = 0x0080;
const ES_READONLY: u32 = 0x0800;
const BS_PUSHBUTTON: u32 = 0x0000_0000;
const CS_HREDRAW: u32 = 0x0002;
const CS_VREDRAW: u32 = 0x0001;
const COLOR_WINDOW: usize = 5;
const CW_USEDEFAULT: i32 = 0x8000_0000u32 as i32;
const SW_SHOW: i32 = 5;
const WM_CREATE: u32 = 0x0001;
const WM_DESTROY: u32 = 0x0002;
const WM_COMMAND: u32 = 0x0111;
const BN_CLICKED: u16 = 0;
const BS_AUTORADIOBUTTON: u32 = 0x0009;
const WS_GROUP: u32 = 0x0002_0000;
const MB_OK: u32 = 0x0000;
const MB_ICONERROR: u32 = 0x0010;
const OFN_OVERWRITEPROMPT: u32 = 0x0000_0002;
const OFN_HIDEREADONLY: u32 = 0x0000_0004;
const OFN_NOCHANGEDIR: u32 = 0x0000_0008;
const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;
const OFN_EXPLORER: u32 = 0x0008_0000;

const ID_LOAD: usize = 1001;
const ID_PATH: usize = 1002;
const ID_DURATION: usize = 1003;
const ID_EXPORT: usize = 1004;
const ID_DURATION_MODE: usize = 1005;
const ID_END_TIME_MODE: usize = 1006;
const FILE_BUFFER_SIZE: usize = 32_768;

#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
struct Msg {
    hwnd: Hwnd,
    message: u32,
    w_param: Wparam,
    l_param: Lparam,
    time: u32,
    point: Point,
    l_private: u32,
}

type WndProc = unsafe extern "system" fn(Hwnd, u32, Wparam, Lparam) -> Lresult;

#[repr(C)]
struct WndClassW {
    style: u32,
    lpfn_wnd_proc: Option<WndProc>,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: Hinstance,
    h_icon: Hicon,
    h_cursor: Hcursor,
    hbr_background: Hbrush,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
}

#[repr(C)]
struct OpenFileNameW {
    l_struct_size: u32,
    hwnd_owner: Hwnd,
    h_instance: Hinstance,
    lpstr_filter: *const u16,
    lpstr_custom_filter: *mut u16,
    n_max_cust_filter: u32,
    n_filter_index: u32,
    lpstr_file: *mut u16,
    n_max_file: u32,
    lpstr_file_title: *mut u16,
    n_max_file_title: u32,
    lpstr_initial_dir: *const u16,
    lpstr_title: *const u16,
    flags: u32,
    n_file_offset: u16,
    n_file_extension: u16,
    lpstr_def_ext: *const u16,
    l_cust_data: isize,
    lpfn_hook: *mut c_void,
    lp_template_name: *const u16,
    pv_reserved: *mut c_void,
    dw_reserved: u32,
    flags_ex: u32,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(module_name: *const u16) -> Hinstance;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassW(class: *const WndClassW) -> u16;
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Hwnd,
        menu: Hmenu,
        instance: Hinstance,
        param: *mut c_void,
    ) -> Hwnd;
    fn DefWindowProcW(hwnd: Hwnd, message: u32, w_param: Wparam, l_param: Lparam) -> Lresult;
    fn ShowWindow(hwnd: Hwnd, cmd_show: i32) -> Bool;
    fn UpdateWindow(hwnd: Hwnd) -> Bool;
    fn GetMessageW(message: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> Bool;
    fn TranslateMessage(message: *const Msg) -> Bool;
    fn DispatchMessageW(message: *const Msg) -> Lresult;
    fn PostQuitMessage(exit_code: i32);
    fn LoadCursorW(instance: Hinstance, cursor_name: *const u16) -> Hcursor;
    fn MessageBoxW(hwnd: Hwnd, text: *const u16, caption: *const u16, flags: u32) -> i32;
    fn SetWindowTextW(hwnd: Hwnd, text: *const u16) -> Bool;
    fn GetWindowTextLengthW(hwnd: Hwnd) -> i32;
    fn GetWindowTextW(hwnd: Hwnd, text: *mut u16, max_count: i32) -> i32;
    fn CheckRadioButton(hwnd: Hwnd, first: i32, last: i32, check: i32) -> Bool;
}

#[link(name = "comdlg32")]
unsafe extern "system" {
    fn GetOpenFileNameW(file_name: *mut OpenFileNameW) -> Bool;
    fn GetSaveFileNameW(file_name: *mut OpenFileNameW) -> Bool;
    fn CommDlgExtendedError() -> u32;
}

struct AppState {
    path_edit: Hwnd,
    duration_edit: Hwnd,
    input_path: Option<PathBuf>,
    end_time_mode: bool,
    duration_value: String,
    end_time_value: String,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            path_edit: null_mut(),
            duration_edit: null_mut(),
            input_path: None,
            end_time_mode: true,
            duration_value: "00:00:05.0000".to_string(),
            end_time_value: "00:03:00.0000".to_string(),
        }
    }
}

static mut APP_STATE: *mut AppState = null_mut();

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wide_os(value: &OsStr) -> Vec<u16> {
    value.encode_wide().chain(std::iter::once(0)).collect()
}

unsafe fn create_control(
    parent: Hwnd,
    instance: Hinstance,
    class_name: &str,
    text: &str,
    style: u32,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    id: usize,
) -> Hwnd {
    let class = wide(class_name);
    let caption = wide(text);
    CreateWindowExW(
        0,
        class.as_ptr(),
        caption.as_ptr(),
        WS_CHILD | WS_VISIBLE | style,
        x,
        y,
        width,
        height,
        parent,
        id as Hmenu,
        instance,
        null_mut(),
    )
}

unsafe extern "system" fn window_proc(
    hwnd: Hwnd,
    message: u32,
    w_param: Wparam,
    l_param: Lparam,
) -> Lresult {
    match message {
        WM_CREATE => {
            let instance = GetModuleHandleW(null());
            let state_ptr = APP_STATE;
            if !state_ptr.is_null() {
                (*state_ptr).path_edit = create_control(
                    hwnd,
                    instance,
                    "EDIT",
                    "",
                    WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL | ES_READONLY,
                    20,
                    22,
                    360,
                    25,
                    ID_PATH,
                );
                create_control(
                    hwnd,
                    instance,
                    "BUTTON",
                    "Load (WAV or MP3)",
                    BS_PUSHBUTTON | WS_TABSTOP,
                    390,
                    20,
                    165,
                    29,
                    ID_LOAD,
                );
                create_control(
                    hwnd,
                    instance,
                    "BUTTON",
                    "Duration",
                    BS_AUTORADIOBUTTON | WS_GROUP | WS_TABSTOP,
                    20,
                    67,
                    100,
                    28,
                    ID_DURATION_MODE,
                );
                create_control(
                    hwnd,
                    instance,
                    "BUTTON",
                    "End Time",
                    BS_AUTORADIOBUTTON | WS_TABSTOP,
                    125,
                    67,
                    100,
                    28,
                    ID_END_TIME_MODE,
                );
                (*state_ptr).duration_edit = create_control(
                    hwnd,
                    instance,
                    "EDIT",
                    "00:03:00.0000",
                    WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL,
                    235,
                    68,
                    160,
                    26,
                    ID_DURATION,
                );
                create_control(
                    hwnd,
                    instance,
                    "BUTTON",
                    "Export",
                    BS_PUSHBUTTON | WS_TABSTOP,
                    20,
                    116,
                    115,
                    32,
                    ID_EXPORT,
                );
                CheckRadioButton(
                    hwnd,
                    ID_DURATION_MODE as i32,
                    ID_END_TIME_MODE as i32,
                    ID_END_TIME_MODE as i32,
                );
            }
            0
        }
        WM_COMMAND => {
            let id = (w_param & 0xffff) as usize;
            let notification = ((w_param >> 16) & 0xffff) as u16;
            if notification == BN_CLICKED {
                if id == ID_LOAD {
                    if let Some(path) = choose_input(hwnd) {
                        if !is_supported_extension(&path) {
                            show_error(hwnd, "Only WAV and MP3 files are supported.");
                        } else {
                            let text = wide_os(path.as_os_str());
                            let state_ptr = APP_STATE;
                            if !state_ptr.is_null() {
                                (*state_ptr).input_path = Some(path);
                                SetWindowTextW((*state_ptr).path_edit, text.as_ptr());
                            }
                        }
                    }
                } else if id == ID_DURATION_MODE || id == ID_END_TIME_MODE {
                    switch_time_mode(hwnd, id == ID_END_TIME_MODE);
                } else if id == ID_EXPORT {
                    export_from_window(hwnd);
                }
            }
            0
        }
        WM_DESTROY => {
            if !APP_STATE.is_null() {
                drop(Box::from_raw(APP_STATE));
                APP_STATE = null_mut();
            }
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, message, w_param, l_param),
    }
}

unsafe fn show_error(hwnd: Hwnd, text: &str) {
    let message = wide(text);
    let caption = wide("Simple Wave Cutter");
    MessageBoxW(
        hwnd,
        message.as_ptr(),
        caption.as_ptr(),
        MB_OK | MB_ICONERROR,
    );
}

unsafe fn get_control_text(hwnd: Hwnd) -> String {
    let length = GetWindowTextLengthW(hwnd).max(0) as usize;
    let mut buffer = vec![0u16; length + 1];
    GetWindowTextW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32);
    let actual = buffer
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..actual])
}

unsafe fn choose_input(owner: Hwnd) -> Option<PathBuf> {
    let filter = wide("Load (WAV or MP3)\0*.wav;*.mp3\0\0");
    let title = wide("Load (WAV or MP3)");
    let mut buffer = vec![0u16; FILE_BUFFER_SIZE];
    let mut ofn: OpenFileNameW = zeroed();
    ofn.l_struct_size = size_of::<OpenFileNameW>() as u32;
    ofn.hwnd_owner = owner;
    ofn.lpstr_filter = filter.as_ptr();
    ofn.n_filter_index = 1;
    ofn.lpstr_file = buffer.as_mut_ptr();
    ofn.n_max_file = buffer.len() as u32;
    ofn.lpstr_title = title.as_ptr();
    ofn.flags =
        OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR;
    if GetOpenFileNameW(&mut ofn) == 0 {
        let error = CommDlgExtendedError();
        if error != 0 {
            show_error(owner, &format!("The file dialog failed (0x{error:08X})."));
        }
        return None;
    }
    let end = buffer
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(buffer.len());
    Some(PathBuf::from(OsString::from_wide(&buffer[..end])))
}

unsafe fn choose_output(owner: Hwnd, input: &Path) -> Result<Option<PathBuf>, String> {
    let ext = input
        .extension()
        .and_then(|value| value.to_str())
        .ok_or_else(|| "The input file extension is missing.".to_string())?
        .to_ascii_lowercase();
    let filter_text = if ext == "wav" {
        "Export (*.wav)\0*.wav\0\0"
    } else {
        "Export (*.mp3)\0*.mp3\0\0"
    };
    let filter = wide(filter_text);
    let title = wide("Export");
    let default_ext = wide(&ext);
    let stem = input
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("Audio");
    let default_path = input.with_file_name(format!("{stem}_cut.{ext}"));
    let mut buffer = vec![0u16; FILE_BUFFER_SIZE];
    let default_wide: Vec<u16> = default_path.as_os_str().encode_wide().collect();
    if default_wide.len() + 1 > buffer.len() {
        return Err("The suggested output path is too long.".to_string());
    }
    buffer[..default_wide.len()].copy_from_slice(&default_wide);
    let mut ofn: OpenFileNameW = zeroed();
    ofn.l_struct_size = size_of::<OpenFileNameW>() as u32;
    ofn.hwnd_owner = owner;
    ofn.lpstr_filter = filter.as_ptr();
    ofn.n_filter_index = 1;
    ofn.lpstr_file = buffer.as_mut_ptr();
    ofn.n_max_file = buffer.len() as u32;
    ofn.lpstr_title = title.as_ptr();
    ofn.lpstr_def_ext = default_ext.as_ptr();
    ofn.flags =
        OFN_EXPLORER | OFN_PATHMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR | OFN_OVERWRITEPROMPT;
    if GetSaveFileNameW(&mut ofn) == 0 {
        let error = CommDlgExtendedError();
        if error == 0 {
            return Ok(None);
        }
        return Err(format!("The file dialog failed (0x{error:08X})."));
    }
    let end = buffer
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(buffer.len());
    let mut output = PathBuf::from(OsString::from_wide(&buffer[..end]));
    output.set_extension(ext);
    Ok(Some(output))
}

unsafe fn export_from_window(hwnd: Hwnd) {
    let state_ptr = APP_STATE;
    if state_ptr.is_null() {
        return;
    }
    let Some(input) = (*state_ptr).input_path.clone() else {
        show_error(hwnd, "Load a WAV or MP3 file first.");
        return;
    };
    let duration_text = get_control_text((*state_ptr).duration_edit);
    if (*state_ptr).end_time_mode {
        (*state_ptr).end_time_value = duration_text.clone();
    } else {
        (*state_ptr).duration_value = duration_text.clone();
    }
    let cut_seconds = match parse_duration(duration_text.trim()) {
        Ok(value) => value,
        Err(error) => {
            show_error(hwnd, &error);
            return;
        }
    };
    let output = match choose_output(hwnd, &input) {
        Ok(Some(path)) => path,
        Ok(None) => return,
        Err(error) => {
            show_error(hwnd, &error);
            return;
        }
    };
    if same_path(&input, &output) {
        show_error(
            hwnd,
            "Choose a different output file to keep the input unchanged.",
        );
        return;
    }
    let mode = if (*state_ptr).end_time_mode {
        TrimMode::EndTime
    } else {
        TrimMode::Duration
    };
    match trim_file(&input, cut_seconds, mode) {
        Ok((bytes, _actual_cut)) => {
            if let Err(error) = fs::write(&output, bytes) {
                show_error(hwnd, &format!("Could not write the output file: {error}"));
            }
        }
        Err(error) => show_error(hwnd, &error),
    }
}

unsafe fn switch_time_mode(hwnd: Hwnd, end_time_mode: bool) {
    let state_ptr = APP_STATE;
    if state_ptr.is_null() || (*state_ptr).end_time_mode == end_time_mode {
        return;
    }
    let current_value = get_control_text((*state_ptr).duration_edit);
    if (*state_ptr).end_time_mode {
        (*state_ptr).end_time_value = current_value;
    } else {
        (*state_ptr).duration_value = current_value;
    }
    (*state_ptr).end_time_mode = end_time_mode;
    let next_value = if end_time_mode {
        (*state_ptr).end_time_value.clone()
    } else {
        (*state_ptr).duration_value.clone()
    };
    CheckRadioButton(
        hwnd,
        ID_DURATION_MODE as i32,
        ID_END_TIME_MODE as i32,
        if end_time_mode {
            ID_END_TIME_MODE as i32
        } else {
            ID_DURATION_MODE as i32
        },
    );
    let text = wide(&next_value);
    SetWindowTextW((*state_ptr).duration_edit, text.as_ptr());
}

fn is_supported_extension(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|value| value.to_str())
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some("wav" | "mp3")
    )
}

fn parse_duration(value: &str) -> Result<f64, String> {
    let format_error = || "Enter Duration as HH:MM:SS.PPPP (example: 00:01:00.0000).".to_string();
    let (clock, fraction) = value.split_once('.').ok_or_else(format_error)?;
    if fraction.len() != 4 || !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(format_error());
    }
    let fields: Vec<&str> = clock.split(':').collect();
    if fields.len() != 3
        || fields[0].len() != 2
        || fields[1].len() != 2
        || fields[2].len() != 2
        || fields
            .iter()
            .any(|field| !field.bytes().all(|byte| byte.is_ascii_digit()))
    {
        return Err(format_error());
    }
    let hours: u64 = fields[0].parse().map_err(|_| format_error())?;
    let minutes: u64 = fields[1].parse().map_err(|_| format_error())?;
    let seconds: u64 = fields[2].parse().map_err(|_| format_error())?;
    let subsecond: u64 = fraction.parse().map_err(|_| format_error())?;
    if minutes > 59 || seconds > 59 {
        return Err("Minutes and seconds must be between 00 and 59.".to_string());
    }
    let ticks = (((hours * 60 + minutes) * 60 + seconds) * 10_000) + subsecond;
    if ticks == 0 {
        return Err("Duration must be greater than 00:00:00.0000.".to_string());
    }
    Ok(ticks as f64 / 10_000.0)
}

fn same_path(left: &Path, right: &Path) -> bool {
    let left = fs::canonicalize(left).unwrap_or_else(|_| left.to_path_buf());
    let right = fs::canonicalize(right).unwrap_or_else(|_| right.to_path_buf());
    left.to_string_lossy()
        .eq_ignore_ascii_case(&right.to_string_lossy())
}

#[derive(Clone, Copy)]
enum TrimMode {
    Duration,
    EndTime,
}

fn trim_file(input: &Path, value_seconds: f64, mode: TrimMode) -> Result<(Vec<u8>, f64), String> {
    if !value_seconds.is_finite() || value_seconds <= 0.0 {
        return Err("The selected time must be greater than 00:00:00.0000.".to_string());
    }
    let bytes =
        fs::read(input).map_err(|error| format!("Could not read the input file: {error}"))?;
    if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WAVE") {
        trim_wav(bytes, value_seconds, mode)
    } else if input
        .extension()
        .and_then(|value| value.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
        == Some("mp3")
    {
        trim_mp3(bytes, value_seconds, mode)
    } else {
        Err("The selected file is not a supported WAV or MP3 file.".to_string())
    }
}

#[derive(Clone, Copy)]
struct WavChunk {
    id: [u8; 4],
    header: usize,
    payload: usize,
    size: usize,
    padded_end: usize,
}

fn trim_wav(
    mut bytes: Vec<u8>,
    value_seconds: f64,
    mode: TrimMode,
) -> Result<(Vec<u8>, f64), String> {
    if bytes.len() < 12 || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("The WAV RIFF header is invalid.".to_string());
    }
    let original_riff_size = read_u32_le(&bytes, 4)? as usize;
    let riff_end = original_riff_size
        .checked_add(8)
        .ok_or_else(|| "The WAV RIFF size is invalid.".to_string())?;
    if riff_end > bytes.len() || riff_end < 12 {
        return Err("The WAV RIFF size exceeds the file length.".to_string());
    }
    let mut chunks = Vec::new();
    let mut offset = 12usize;
    while offset + 8 <= riff_end {
        let mut id = [0u8; 4];
        id.copy_from_slice(&bytes[offset..offset + 4]);
        let size = read_u32_le(&bytes, offset + 4)? as usize;
        let payload = offset + 8;
        let data_end = payload
            .checked_add(size)
            .ok_or_else(|| "A WAV chunk size is invalid.".to_string())?;
        let padded_end = data_end + (size & 1);
        if padded_end > riff_end {
            return Err(format!(
                "WAV chunk {:?} exceeds the RIFF bounds.",
                String::from_utf8_lossy(&id)
            ));
        }
        chunks.push(WavChunk {
            id,
            header: offset,
            payload,
            size,
            padded_end,
        });
        offset = padded_end;
    }
    if offset != riff_end {
        return Err("The WAV chunk table is malformed.".to_string());
    }
    let fmt_chunks: Vec<_> = chunks
        .iter()
        .filter(|chunk| &chunk.id == b"fmt ")
        .copied()
        .collect();
    let data_chunks: Vec<_> = chunks
        .iter()
        .filter(|chunk| &chunk.id == b"data")
        .copied()
        .collect();
    if fmt_chunks.len() != 1 || data_chunks.len() != 1 {
        return Err("The WAV must contain exactly one fmt chunk and one data chunk.".to_string());
    }
    let fmt = fmt_chunks[0];
    if fmt.size < 16 {
        return Err("The WAV fmt chunk is too short.".to_string());
    }
    let format_code = read_u16_le(&bytes, fmt.payload)?;
    let sample_rate = read_u32_le(&bytes, fmt.payload + 4)?;
    let block_align = read_u16_le(&bytes, fmt.payload + 12)? as usize;
    let bits_per_sample = read_u16_le(&bytes, fmt.payload + 14)?;
    let encoding = match format_code {
        1 => 1,
        3 => 3,
        0xFFFE => {
            if fmt.size < 40 {
                return Err("The extensible WAV fmt chunk is incomplete.".to_string());
            }
            let subtype = read_u32_le(&bytes, fmt.payload + 24)?;
            let guid_tail = &bytes[fmt.payload + 28..fmt.payload + 40];
            let expected_tail = [0, 0, 0x10, 0, 0x80, 0, 0, 0xAA, 0, 0x38, 0x9B, 0x71];
            if guid_tail != expected_tail || !matches!(subtype, 1 | 3) {
                return Err(
                    "Only PCM and IEEE float extensible WAV files are supported.".to_string(),
                );
            }
            subtype
        }
        _ => {
            return Err("Only uncompressed PCM and IEEE float WAV files are supported.".to_string())
        }
    };
    if sample_rate == 0 || block_align == 0 || bits_per_sample == 0 {
        return Err("The WAV sample format is invalid.".to_string());
    }
    if !matches!(encoding, 1 | 3) {
        return Err("The WAV sample format is not supported.".to_string());
    }
    let data_chunk = data_chunks[0];
    if data_chunk.size % block_align != 0 {
        return Err("The WAV data chunk does not contain whole sample frames.".to_string());
    }
    let total_frames = data_chunk.size / block_align;
    let frames_to_remove = match mode {
        TrimMode::Duration => {
            let requested = ((value_seconds * sample_rate as f64).round() as u64).max(1);
            if requested >= total_frames as u64 {
                return Err("Duration must be shorter than the WAV file.".to_string());
            }
            requested
        }
        TrimMode::EndTime => {
            let source_seconds = total_frames as f64 / sample_rate as f64;
            if value_seconds > source_seconds {
                return Err(
                    "End Time must not be later than the WAV file's current end.".to_string(),
                );
            }
            let target_frames = (value_seconds * sample_rate as f64).round() as u64;
            if target_frames == 0 || target_frames > total_frames as u64 {
                return Err("End Time is outside the supported WAV duration.".to_string());
            }
            total_frames as u64 - target_frames
        }
    };
    if frames_to_remove == 0 {
        return Ok((bytes, 0.0));
    }
    let remove_bytes = usize::try_from(frames_to_remove)
        .ok()
        .and_then(|frames| frames.checked_mul(block_align))
        .ok_or_else(|| "The requested duration is too large.".to_string())?;
    let new_data_size = data_chunk.size - remove_bytes;
    let new_chunk_total = 8 + new_data_size + (new_data_size & 1);
    let old_chunk_total = data_chunk.padded_end - data_chunk.header;
    let size_delta = old_chunk_total - new_chunk_total;
    let mut replacement = Vec::with_capacity(new_chunk_total);
    replacement.extend_from_slice(&bytes[data_chunk.header..data_chunk.header + 4]);
    replacement.extend_from_slice(&(new_data_size as u32).to_le_bytes());
    replacement.extend_from_slice(&bytes[data_chunk.payload..data_chunk.payload + new_data_size]);
    if new_data_size & 1 != 0 {
        replacement.push(0);
    }
    bytes.splice(data_chunk.header..data_chunk.padded_end, replacement);
    let new_riff_size = original_riff_size
        .checked_sub(size_delta)
        .ok_or_else(|| "The output WAV RIFF size is invalid.".to_string())?;
    bytes[4..8].copy_from_slice(&(new_riff_size as u32).to_le_bytes());
    if encoding == 3 {
        update_fact_sample_count(
            &mut bytes,
            new_riff_size as usize + 8,
            (total_frames as u64 - frames_to_remove) as u32,
        )?;
    }
    Ok((bytes, frames_to_remove as f64 / sample_rate as f64))
}

fn update_fact_sample_count(bytes: &mut [u8], riff_end: usize, frames: u32) -> Result<(), String> {
    let mut offset = 12usize;
    while offset + 8 <= riff_end {
        let size = read_u32_le(bytes, offset + 4)? as usize;
        let payload = offset + 8;
        let end = payload
            .checked_add(size)
            .ok_or_else(|| "A WAV chunk size is invalid.".to_string())?;
        let padded_end = end + (size & 1);
        if padded_end > riff_end {
            return Err("A WAV chunk exceeds the RIFF bounds.".to_string());
        }
        if &bytes[offset..offset + 4] == b"fact" && size >= 4 {
            bytes[payload..payload + 4].copy_from_slice(&frames.to_le_bytes());
        }
        offset = padded_end;
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct Mp3Frame {
    start: usize,
    end: usize,
    sample_rate: u32,
    samples: u16,
    version: u8,
    mono: bool,
}

fn trim_mp3(
    mut bytes: Vec<u8>,
    value_seconds: f64,
    mode: TrimMode,
) -> Result<(Vec<u8>, f64), String> {
    let audio_start = id3v2_end(&bytes)?;
    let audio_end = trailing_tag_start(&bytes, audio_start)?;
    if audio_end <= audio_start {
        return Err("The MP3 contains no audio frames.".to_string());
    }
    let first_start = (audio_start..audio_end.saturating_sub(3).min(audio_start + 65_536))
        .find(|&offset| {
            parse_mp3_header(&bytes[offset..]).is_some_and(|frame| {
                let end = offset + frame.0;
                end <= audio_end && (end == audio_end || parse_mp3_header(&bytes[end..]).is_some())
            })
        })
        .ok_or_else(|| "No valid MP3 Layer III frame sequence was found.".to_string())?;

    let mut frames = Vec::new();
    let mut position = first_start;
    let mut trailing_padding_start = audio_end;
    while position + 4 <= audio_end {
        let Some((frame_len, sample_rate, samples, version, mono)) =
            parse_mp3_header(&bytes[position..])
        else {
            if bytes[position..audio_end].iter().all(|byte| *byte == 0) {
                trailing_padding_start = position;
                break;
            }
            return Err(format!("Invalid MP3 frame at byte {position}."));
        };
        let end = position
            .checked_add(frame_len)
            .ok_or_else(|| "An MP3 frame size is invalid.".to_string())?;
        if end > audio_end {
            return Err("The MP3 ends in an incomplete frame.".to_string());
        }
        if let Some(first) = frames.first() {
            let first: &Mp3Frame = first;
            if sample_rate != first.sample_rate
                || samples != first.samples
                || version != first.version
            {
                return Err(
                    "MP3 frames with changing MPEG versions or sample rates are not supported."
                        .to_string(),
                );
            }
        }
        frames.push(Mp3Frame {
            start: position,
            end,
            sample_rate,
            samples,
            version,
            mono,
        });
        position = end;
    }
    if frames.is_empty() {
        return Err("The MP3 contains no valid audio frames.".to_string());
    }
    if position < audio_end && trailing_padding_start == audio_end {
        if bytes[position..audio_end].iter().all(|byte| *byte == 0) {
            trailing_padding_start = position;
        } else {
            return Err("Unsupported data was found after the MP3 audio frames.".to_string());
        }
    }
    let first = frames[0];
    let sample_rate = first.sample_rate;
    let samples_per_frame = first.samples as f64;
    let (keep_count, end_padding) = match mode {
        TrimMode::Duration => {
            let frames_to_remove =
                ((value_seconds * sample_rate as f64 / samples_per_frame).ceil() as usize).max(1);
            if frames_to_remove >= frames.len() {
                return Err("Duration must be shorter than the MP3 file.".to_string());
            }
            (frames.len() - frames_to_remove, None)
        }
        TrimMode::EndTime => {
            let target_samples = (value_seconds * sample_rate as f64).round() as u64;
            if target_samples == 0 {
                return Err("End Time must include at least one MP3 frame.".to_string());
            }
            let total_samples = frames.len() as u64 * first.samples as u64;
            if let Some((delay, padding)) = read_lame_gapless_info(&bytes, first) {
                let source_samples = total_samples.saturating_sub(delay as u64 + padding as u64);
                if target_samples > source_samples {
                    return Err(
                        "End Time must not be later than the MP3 file's current end.".to_string(),
                    );
                }
                let needed_samples = target_samples + delay as u64;
                let requested_frames = needed_samples.div_ceil(first.samples as u64) as usize;
                if requested_frames == 0 || requested_frames > frames.len() {
                    return Err("End Time is outside the supported MP3 duration.".to_string());
                }
                let output_padding =
                    requested_frames as u64 * first.samples as u64 - needed_samples;
                if output_padding > 0x0FFF {
                    return Err(
                        "End Time cannot be represented by this MP3 gapless header.".to_string()
                    );
                }
                (requested_frames, Some(output_padding as u16))
            } else {
                let source_seconds = total_samples as f64 / sample_rate as f64;
                if value_seconds > source_seconds {
                    return Err(
                        "End Time must not be later than the MP3 file's current end.".to_string(),
                    );
                }
                let requested_frames =
                    (value_seconds * sample_rate as f64 / samples_per_frame).round() as usize;
                if requested_frames == 0 {
                    return Err("End Time must include at least one MP3 frame.".to_string());
                }
                if requested_frames > frames.len() {
                    return Err("End Time is outside the supported MP3 duration.".to_string());
                }
                (requested_frames, None)
            }
        }
    };
    let frames_to_remove = frames.len() - keep_count;
    let kept_bytes: usize = frames[..keep_count]
        .iter()
        .map(|frame| frame.end - frame.start)
        .sum();
    if frames_to_remove > 0 || matches!(mode, TrimMode::EndTime) {
        update_mp3_duration_metadata(&mut bytes, &frames, keep_count, kept_bytes, end_padding);
    }
    if frames_to_remove > 0 {
        let cut_start = frames[keep_count].start;
        let cut_end = frames.last().unwrap().end;
        bytes.drain(cut_start..cut_end);
    }
    let removed_samples = frames_to_remove as u64 * first.samples as u64;
    let _ = trailing_padding_start;
    Ok((bytes, removed_samples as f64 / sample_rate as f64))
}

fn parse_mp3_header(bytes: &[u8]) -> Option<(usize, u32, u16, u8, bool)> {
    if bytes.len() < 4 {
        return None;
    }
    let header = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    if header & 0xFFE0_0000 != 0xFFE0_0000 {
        return None;
    }
    let version_bits = ((header >> 19) & 0x3) as u8;
    let layer_bits = ((header >> 17) & 0x3) as u8;
    let bitrate_index = ((header >> 12) & 0xF) as usize;
    let sample_index = ((header >> 10) & 0x3) as usize;
    let padding = ((header >> 9) & 1) as usize;
    let mono = ((header >> 6) & 0x3) == 3;
    if version_bits == 1
        || layer_bits != 1
        || bitrate_index == 0
        || bitrate_index == 15
        || sample_index == 3
    {
        return None;
    }
    let mpeg1 = version_bits == 3;
    let bitrate_table: [u16; 16] = if mpeg1 {
        [
            0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 0,
        ]
    } else {
        [
            0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 0,
        ]
    };
    let mut sample_rate = [44_100u32, 48_000, 32_000][sample_index];
    if version_bits == 2 {
        sample_rate /= 2;
    } else if version_bits == 0 {
        sample_rate /= 4;
    }
    let bitrate = bitrate_table[bitrate_index] as usize * 1000;
    let coefficient = if mpeg1 { 144 } else { 72 };
    let frame_len = coefficient * bitrate / sample_rate as usize + padding;
    if frame_len < 4 {
        return None;
    }
    Some((
        frame_len,
        sample_rate,
        if mpeg1 { 1152 } else { 576 },
        version_bits,
        mono,
    ))
}

fn id3v2_end(bytes: &[u8]) -> Result<usize, String> {
    if bytes.len() < 3 || &bytes[..3] != b"ID3" {
        return Ok(0);
    }
    if bytes.len() < 10 {
        return Err("The ID3v2 header is incomplete.".to_string());
    }
    let mut tag_size = 0usize;
    for byte in &bytes[6..10] {
        if byte & 0x80 != 0 {
            return Err("The ID3v2 size field is invalid.".to_string());
        }
        tag_size = (tag_size << 7) | (*byte as usize);
    }
    let end = 10usize
        .checked_add(tag_size)
        .ok_or_else(|| "The ID3v2 tag size is invalid.".to_string())?;
    if end > bytes.len() {
        return Err("The ID3v2 tag exceeds the MP3 file length.".to_string());
    }
    Ok(end)
}

fn trailing_tag_start(bytes: &[u8], audio_start: usize) -> Result<usize, String> {
    let mut end = bytes.len();
    if end >= audio_start + 128 && &bytes[end - 128..end - 125] == b"TAG" {
        end -= 128;
    }
    if end >= audio_start + 32 && &bytes[end - 32..end - 24] == b"APETAGEX" {
        let size = read_u32_le(bytes, end - 20)? as usize;
        if size < 32 || size > end - audio_start {
            return Err("The trailing APE tag size is invalid.".to_string());
        }
        let mut tag_start = end - size;
        if tag_start >= audio_start + 32 && &bytes[tag_start - 32..tag_start - 24] == b"APETAGEX" {
            tag_start -= 32;
        }
        end = tag_start;
    }
    Ok(end)
}

fn find_lame_tag(bytes: &[u8], first: Mp3Frame) -> Option<usize> {
    if first.end > bytes.len() || first.start + 4 > bytes.len() {
        return None;
    }
    let header = u32::from_be_bytes([
        bytes[first.start],
        bytes[first.start + 1],
        bytes[first.start + 2],
        bytes[first.start + 3],
    ]);
    let has_crc = ((header >> 16) & 1) == 0;
    let side_info = if first.version == 3 {
        if first.mono {
            17
        } else {
            32
        }
    } else if first.mono {
        9
    } else {
        17
    };
    let xing = first.start + 4 + if has_crc { 2 } else { 0 } + side_info;
    if xing + 8 > first.end
        || (bytes.get(xing..xing + 4) != Some(b"Xing")
            && bytes.get(xing..xing + 4) != Some(b"Info"))
    {
        return None;
    }
    let flags = u32::from_be_bytes([
        bytes[xing + 4],
        bytes[xing + 5],
        bytes[xing + 6],
        bytes[xing + 7],
    ]);
    let mut field = xing + 8;
    for (flag, size) in [(1, 4), (2, 4), (4, 100), (8, 4)] {
        if flags & flag != 0 {
            field = field.checked_add(size)?;
            if field > first.end {
                return None;
            }
        }
    }
    bytes[field..first.end]
        .windows(4)
        .position(|window| window == b"LAME")
        .map(|relative| field + relative)
        .filter(|&offset| offset + 24 <= first.end)
}

fn read_lame_gapless_info(bytes: &[u8], first: Mp3Frame) -> Option<(u16, u16)> {
    let lame = find_lame_tag(bytes, first)?;
    let delay = ((bytes[lame + 21] as u16) << 4) | ((bytes[lame + 22] as u16) >> 4);
    let padding = (((bytes[lame + 22] & 0x0F) as u16) << 8) | bytes[lame + 23] as u16;
    Some((delay, padding))
}

fn update_mp3_duration_metadata(
    bytes: &mut [u8],
    frames: &[Mp3Frame],
    keep_count: usize,
    kept_bytes: usize,
    end_padding: Option<u16>,
) {
    if frames.is_empty() || keep_count == 0 {
        return;
    }
    let first = frames[0];
    if first.end > bytes.len() || first.start + 4 > bytes.len() {
        return;
    }
    let header = u32::from_be_bytes([
        bytes[first.start],
        bytes[first.start + 1],
        bytes[first.start + 2],
        bytes[first.start + 3],
    ]);
    let has_crc = ((header >> 16) & 1) == 0;
    let side_info = if first.version == 3 {
        if first.mono {
            17
        } else {
            32
        }
    } else if first.mono {
        9
    } else {
        17
    };
    let xing = first.start + 4 + if has_crc { 2 } else { 0 } + side_info;
    if xing + 8 <= first.end
        && (bytes.get(xing..xing + 4) == Some(b"Xing")
            || bytes.get(xing..xing + 4) == Some(b"Info"))
    {
        let flags = u32::from_be_bytes([
            bytes[xing + 4],
            bytes[xing + 5],
            bytes[xing + 6],
            bytes[xing + 7],
        ]);
        let mut field = xing + 8;
        if flags & 1 != 0 && field + 4 <= first.end {
            bytes[field..field + 4].copy_from_slice(&(keep_count as u32).to_be_bytes());
            field += 4;
        }
        if flags & 2 != 0 && field + 4 <= first.end {
            bytes[field..field + 4]
                .copy_from_slice(&(kept_bytes.min(u32::MAX as usize) as u32).to_be_bytes());
            field += 4;
        }
        if flags & 4 != 0 && field + 100 <= first.end {
            let mut prefix = Vec::with_capacity(keep_count + 1);
            prefix.push(0usize);
            for frame in &frames[..keep_count] {
                prefix.push(prefix.last().copied().unwrap_or(0) + (frame.end - frame.start));
            }
            for index in 0..100 {
                let frame_index = index * keep_count / 100;
                let offset = prefix[frame_index.min(keep_count - 1)];
                let value = if kept_bytes == 0 {
                    0
                } else {
                    ((offset as u128 * 256) / kept_bytes as u128).min(255) as u8
                };
                bytes[field + index] = value;
            }
        }
        if let Some(lame) = find_lame_tag(bytes, first) {
            let padding = end_padding.unwrap_or(0).min(0x0FFF);
            bytes[lame + 22] = (bytes[lame + 22] & 0xF0) | ((padding >> 8) as u8 & 0x0F);
            bytes[lame + 23] = padding as u8;
        }
    }
    let vbri = first.start + 36;
    if vbri + 18 <= first.end && bytes.get(vbri..vbri + 4) == Some(b"VBRI") {
        bytes[vbri + 10..vbri + 14]
            .copy_from_slice(&(kept_bytes.min(u32::MAX as usize) as u32).to_be_bytes());
        bytes[vbri + 14..vbri + 18]
            .copy_from_slice(&(keep_count.min(u32::MAX as usize) as u32).to_be_bytes());
    }
}

fn read_u16_le(bytes: &[u8], offset: usize) -> Result<u16, String> {
    let slice = bytes
        .get(offset..offset + 2)
        .ok_or_else(|| "Unexpected end of file while reading a 16-bit field.".to_string())?;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32_le(bytes: &[u8], offset: usize) -> Result<u32, String> {
    let slice = bytes
        .get(offset..offset + 4)
        .ok_or_else(|| "Unexpected end of file while reading a 32-bit field.".to_string())?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn main() {
    unsafe {
        let instance = GetModuleHandleW(null());
        let class_name = wide("SimpleWaveCutterWindow");
        let title = wide("Simple Wave Cutter");
        let cursor = LoadCursorW(null_mut(), 32_512usize as *const u16);
        let class = WndClassW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfn_wnd_proc: Some(window_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: instance,
            h_icon: null_mut(),
            h_cursor: cursor,
            hbr_background: (COLOR_WINDOW + 1) as Hbrush,
            lpsz_menu_name: null(),
            lpsz_class_name: class_name.as_ptr(),
        };
        if RegisterClassW(&class) == 0 {
            let message = wide("Could not register the application window.");
            MessageBoxW(
                null_mut(),
                message.as_ptr(),
                title.as_ptr(),
                MB_OK | MB_ICONERROR,
            );
            return;
        }
        APP_STATE = Box::into_raw(Box::new(AppState::default()));
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            580,
            210,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        if hwnd.is_null() {
            if !APP_STATE.is_null() {
                drop(Box::from_raw(APP_STATE));
                APP_STATE = null_mut();
            }
            let message = wide("Could not create the application window.");
            MessageBoxW(
                null_mut(),
                message.as_ptr(),
                title.as_ptr(),
                MB_OK | MB_ICONERROR,
            );
            return;
        }
        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);
        let mut message: Msg = zeroed();
        loop {
            let result = GetMessageW(&mut message, null_mut(), 0, 0);
            if result <= 0 {
                break;
            }
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}
