//! Easily-accessible and frequently-shared data.

use crate::*;

use std::{
    fmt,
    ops::{DivAssign, MulAssign},
    path::PathBuf,
};

use std::sync::Mutex;
use wgpu::BindGroup;

use strum::{EnumString, FromRepr};

use serde::{Deserialize, Serialize};

#[rustfmt::skip]
#[repr(C)]
#[derive(Debug,Serialize,Deserialize,Default,Copy,Clone,bytemuck::Pod,bytemuck::Zeroable)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl From<egui::Pos2> for Vec2 {
    fn from(pos: egui::Pos2) -> Vec2 {
        Vec2::new(pos.x, pos.y)
    }
}

impl From<egui::Vec2> for Vec2 {
    fn from(pos: egui::Vec2) -> Vec2 {
        Vec2::new(pos.x, pos.y)
    }
}

impl From<(u32, u32)> for Vec2 {
    fn from(pos: (u32, u32)) -> Vec2 {
        Vec2::new(pos.0 as f32, pos.1 as f32)
    }
}

impl Into<egui::Pos2> for Vec2 {
    fn into(self) -> egui::Pos2 {
        egui::Pos2::new(self.x, self.y)
    }
}

impl Into<egui::Vec2> for Vec2 {
    fn into(self) -> egui::Vec2 {
        egui::Vec2::new(self.x, self.y)
    }
}

impl Vec2 {
    pub const ZERO: Self = Self::new(0., 0.);

    pub const fn new(x: f32, y: f32) -> Vec2 {
        Vec2 { x, y }
    }

    pub fn mag(&self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub fn normalize(&self) -> Vec2 {
        let mag = self.mag();
        if mag == 0. {
            return Vec2::default();
        }
        Vec2::new(self.x / mag, self.y / mag)
    }

    pub fn floor(&self) -> Self {
        Vec2::new(self.x.floor(), self.y.floor())
    }
}

impl MulAssign<f32> for Vec2 {
    fn mul_assign(&mut self, other: f32) {
        self.x *= other;
        self.y *= other;
    }
}

impl DivAssign<f32> for Vec2 {
    fn div_assign(&mut self, other: f32) {
        self.x /= other;
        self.y /= other;
    }
}

macro_rules! impl_assign_for_vec2 {
    ($trait:ident, $method:ident, $op:tt) => {
        impl std::ops::$trait for Vec2 {
            fn $method(&mut self, other: Vec2) {
                self.x $op other.x;
                self.y $op other.y;
            }
        }
    };
}

impl_assign_for_vec2!(AddAssign, add_assign, +=);
impl_assign_for_vec2!(SubAssign, sub_assign, -=);
impl_assign_for_vec2!(DivAssign, div_assign, /=);
impl_assign_for_vec2!(MulAssign, mul_assign, *=);

macro_rules! impl_for_vec2 {
    ($trait:ident, $method:ident, $op:tt) => {
        impl std::ops::$trait for Vec2 {
            type Output = Self;

            #[inline(always)]
            fn $method(self, rhs: Self) -> Self {
                Self {
                    x: self.x $op rhs.x,
                    y: self.y $op rhs.y,
                }
            }
        }
    };
}

impl_for_vec2!(Add, add, +);
impl_for_vec2!(Sub, sub, -);
impl_for_vec2!(Mul, mul, *);
impl_for_vec2!(Div, div, /);

macro_rules! impl_f32_for_vec2 {
    ($trait:ident, $method:ident, $op:tt) => {
        impl std::ops::$trait<f32> for Vec2 {
            type Output = Self;

            #[inline(always)]
            fn $method(self, rhs: f32) -> Self {
                Self {
                    x: self.x $op rhs,
                    y: self.y $op rhs,
                }
            }
        }
    };
}

impl_f32_for_vec2!(Sub, sub, -);
impl_f32_for_vec2!(Mul, mul, *);
impl_f32_for_vec2!(Div, div, /);

impl PartialEq for Vec2 {
    fn eq(&self, other: &Vec2) -> bool {
        return self.x == other.x && self.y == other.y;
    }
}
impl fmt::Display for Vec2 {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let decimal_places = 3;
        let mut p = 0;
        let mut dp = 1.;
        while p < decimal_places {
            dp *= 10.;
            p += 1;
        }

        let x = (self.x * dp).trunc() / dp;
        let y = (self.y * dp).trunc() / dp;
        write!(f, "{}, {}", x, y)
    }
}

/// enable enum names to be cast to string
macro_rules! enum_string {
    ($type:ty) => {
        impl fmt::Display for $type {
            fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(f, "{:?}", self)
            }
        }
    };
}

// Higher-level vertex data, used for the SkF format.
// See GpuVertex for actual vertex data supplied to wgpu
#[rustfmt::skip]
#[repr(C)]
#[derive(PartialEq,serde::Serialize,serde::Deserialize,Copy,Clone,bytemuck::Pod,bytemuck::Zeroable,Debug)]
#[serde(default)]
pub struct Vertex {
    pub id: u32,
    pub pos: Vec2,
    pub uv: Vec2,
    pub init_pos: Vec2,
    #[serde(skip)]
    pub color: Color,
    #[serde(skip)]
    pub add_color: Color,
    #[serde(skip)]
    pub tint: TintColor,
    #[serde(skip)]
    pub offset_rot: f32,
}

// The vertex data supplied to wgpu.
#[rustfmt::skip]
#[repr(C)]
#[derive(PartialEq,serde::Serialize,serde::Deserialize,Copy,Clone,bytemuck::Pod,bytemuck::Zeroable,Debug,Default)]
#[serde(default)]
pub struct GpuVertex {
    pub pos: Vec2,
    pub uv: Vec2,
    #[serde(skip)]
    pub color: VertexColor,
    #[serde(skip)]
    pub add_color: VertexColor,
    #[serde(skip)]
    pub tint: TintColor,
}

impl Default for Vertex {
    fn default() -> Self {
        Vertex {
            id: 0,
            pos: Vec2::default(),
            uv: Vec2::default(),
            init_pos: Vec2::default(),
            color: Color::default(),
            add_color: Color::new(0, 0, 0, 0),
            tint: TintColor::new(1., 1., 1., 1.),
            offset_rot: 0.,
        }
    }
}

impl From<Vertex> for GpuVertex {
    fn from(vert: Vertex) -> GpuVertex {
        GpuVertex {
            pos: vert.pos,
            uv: vert.uv,
            color: vert.color.as_f32(),
            add_color: vert.add_color.as_f32(),
            tint: vert.tint,
        }
    }
}

#[repr(C)]
#[derive(PartialEq, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable, Debug, Default)]
pub struct VertexColor {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

#[rustfmt::skip]
#[repr(C)]
#[derive(PartialEq,Copy,Clone,bytemuck::Pod,bytemuck::Zeroable,Debug,serde::Deserialize,serde::Serialize)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Color {
        Color { r, g, b, a }
    }

    pub fn egui_rgba(self) -> egui::Color32 {
        egui::Color32::from_rgba_premultiplied(self.r, self.g, self.b, self.a)
    }

    pub fn from_egui_rgba(&mut self, rhs: egui::Color32) {
        self.r = rhs.r();
        self.g = rhs.g();
        self.b = rhs.b();
        self.a = rhs.a();
    }

    pub fn as_f32(&self) -> VertexColor {
        VertexColor {
            r: self.r as f32 / 255.,
            g: self.g as f32 / 255.,
            b: self.b as f32 / 255.,
            a: self.a as f32 / 255.,
        }
    }
}

impl std::ops::AddAssign for Color {
    fn add_assign(&mut self, other: Color) {
        macro_rules! add {
            ($col:expr, $other_col:expr) => {
                $col = if let Some(col) = $col.checked_add($other_col) {
                    col
                } else {
                    255
                }
            };
        }
        add!(self.r, other.r);
        add!(self.g, other.g);
        add!(self.b, other.b);
        add!(self.a, other.a);
    }
}

impl std::ops::SubAssign for Color {
    fn sub_assign(&mut self, rhs: Color) {
        self.r = self.r.saturating_sub(rhs.r);
        self.g = self.g.saturating_sub(rhs.g);
        self.b = self.b.saturating_sub(rhs.b);
        self.a = self.a.saturating_sub(rhs.a);
    }
}

impl std::ops::Add for Color {
    type Output = Self;

    #[inline(always)]
    fn add(self, rhs: Self) -> Self {
        Self {
            r: self.r.saturating_add(rhs.r),
            g: self.g.saturating_add(rhs.g),
            b: self.b.saturating_add(rhs.b),
            a: self.a.saturating_add(rhs.a),
        }
    }
}

impl From<egui::Color32> for Color {
    fn from(col: egui::Color32) -> Color {
        Color::new(col.r(), col.g(), col.b(), col.a())
    }
}

impl Into<egui::Color32> for Color {
    fn into(self) -> egui::Color32 {
        egui::Color32::from_rgb(self.r, self.g, self.b)
    }
}

#[rustfmt::skip]
impl Default for Color {
    fn default() -> Self {
        Color {  r: 0, g: 0, b: 0, a: 255 }
    }
}

#[rustfmt::skip]
#[repr(C)]
#[derive(PartialEq, Copy, Clone, serde::Deserialize, serde::Serialize, Default, Debug, bytemuck::Pod,bytemuck::Zeroable)]
pub struct TintColor {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl TintColor {
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> TintColor {
        TintColor { r, g, b, a }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Default, Clone)]
pub struct Camera {
    pub pos: Vec2,
    pub zoom: f32,
    #[serde(skip)]
    pub on_ui: bool,
    #[serde(skip)]
    pub window: Vec2,
    /// Screen px per UI point (UI scale x display scale), so canvas overlays
    /// sized in px match the UI on high-DPI displays. 0 until first set.
    #[serde(skip)]
    pub px_scale: f32,
}

impl Camera {
    pub fn aspect_ratio(&self) -> f32 {
        self.window.y / self.window.x
    }

    /// `px_scale`, or 1 before it's been set.
    pub fn px(&self) -> f32 {
        if self.px_scale > 0. { self.px_scale } else { 1. }
    }
}

/// Input-related fields.
#[derive(Default)]
pub struct InputStates {
    pub mouse: Vec2,
    pub mouse_prev: Vec2,
    pub mouse_prev_left: Vec2, // last mouse pos while left was down
    pub left_clicked: bool,
    pub left_pressed: bool,
    pub right_clicked: bool,
    pub left_down: bool,
    pub right_down: bool,
    pub holding_mod: bool,
    pub holding_shift: bool,
    pub holding_alt: bool,
    pub mouse_init: Option<Vec2>,
    pub scroll_delta: f32,

    pub mod_q: Option<global_hotkey::hotkey::HotKey>,
    pub mod_w: Option<global_hotkey::hotkey::HotKey>,
    pub hotkey_manager: Option<global_hotkey::GlobalHotKeyManager>,
}

#[derive(Clone, Default, PartialEq)]
pub enum SettingsState {
    #[default]
    Ui,
    Editing,
    Rendering,
    Keyboard,
    Colors,
    Misc,
    Agent,
    /// voice generation's providers (docs/LIP_SYNC.md §8)
    Voices,
    /// the Export dialog's Frame Sequence tab
    FrameSequence,
    /// the Export dialog's glTF tab
    Gltf,
}

#[derive(Clone, Default, PartialEq, Debug, FromRepr)]
pub enum PolarId {
    #[default]
    DeleteBone,
    Exiting,
    DeleteAnim,
    DeleteFile,
    DeleteSelectedTextures,
    DeleteStyle,
    DeleteKeyframeLine,
    NewUpdate,
    OpenCrashlog,
    ImportedPsd,
    Retriangulate,
    TraceWithBinds,
    ClearAllBinds,
    OverwriteFrames,
    FramesOutside,
}
enum_string!(PolarId);

#[derive(Clone, Default)]
pub struct ContextMenu {
    pub id: String,
    pub last_id: String,
    pub hide: bool,
    pub keep: bool,
    pub pos: Vec2,
}

impl ContextMenu {
    pub fn show(&mut self, id: &String) {
        self.id = id.clone();
        self.hide = false;
    }

    pub fn close(&mut self) {
        self.hide = true;
        self.keep = false;
        self.id = "".to_string();
    }

    pub fn is(&self, id: &String) -> bool {
        self.id == *id && !self.hide
    }
}

#[derive(Clone, Default)]
pub struct UiBar {
    pub pos: Vec2,
    pub scale: Vec2,
    pub expanded: bool,
    pub prev_expanded: bool,
}

#[derive(Clone, Default, PartialEq)]
pub enum Warnings {
    #[default]
    SameZIndex,
    NoIkTarget,
    IkTargetInChain,
    UnboundBind,
    NoVertsInBind,
    OnlyPath,
    NoWeights,
    EmptyStyles,
    UnusedTextures,
    ClassicMultiBind,
}

#[derive(Clone, Default, PartialEq)]
pub struct Warning {
    pub warn_type: Warnings,
    pub ids: Vec<usize>,
    pub value: f32,
    pub str_values: Vec<String>,
}

impl Warning {
    pub fn new(warn_type: Warnings, ids: Vec<usize>) -> Self {
        Self {
            warn_type,
            ids,
            value: 0.,
            str_values: vec![],
        }
    }

    pub fn valued(warn_type: Warnings, ids: Vec<usize>, value: f32) -> Self {
        Self {
            warn_type,
            ids,
            value,
            str_values: vec![],
        }
    }

    pub fn full(warn_type: Warnings, ids: Vec<usize>, value: f32, str_values: Vec<String>) -> Self {
        Self {
            warn_type,
            ids,
            value,
            str_values,
        }
    }
}

#[derive(Clone, Default)]
pub struct Ui {
    pub startup: Startup,

    /// the Motion Path tool's state
    pub path_ui: crate::path_ui::PathUi,
    /// a render camera being dragged on the canvas
    pub camera_drag: Option<crate::camera_ui::CameraDrag>,
    /// a render camera's panel field is being drag-edited (one undo step per drag)
    pub camera_field_dragging: bool,
    /// the Frame Sequence export's options (docs/FRAME_SEQUENCES.md §5); saved per file
    pub sequence_opts: crate::export_sequence::SequenceOptions,
    /// the Export dialog's glTF options
    pub gltf_opts: crate::gltf_export::GltfOptions,
    /// the artist agreed to overwrite existing frames
    pub sequence_overwrite_ok: bool,
    /// the artist agreed to export frames that leave the camera
    pub sequence_framing_ok: bool,
    /// the export is spritesheets (the Spritesheet tab), not a frame sequence
    pub sequence_sheets: bool,

    pub edit_bar: UiBar,
    pub anim_bar: UiBar,
    pub camera_bar: UiBar,
    pub render_bar: UiBar,

    pub bone_panel_rect: Option<egui::Rect>,
    pub armature_panel_rect: Option<egui::Rect>,
    pub keyframe_panel_rect: Option<egui::Rect>,
    pub top_panel_rect: Option<egui::Rect>,
    pub toolbar_rect: Option<egui::Rect>,
    /// What's left of the window for the canvas, after all panels (egui points).
    pub canvas_rect: Option<egui::Rect>,

    pub rename_id: String,
    // the initial value of what is being edited via input
    pub edit_value: Option<String>,
    pub last_rename_id: String,
    pub last_edit_value: Option<String>,

    // id to identify actions for polar (yes-no) dialog
    pub polar_id: PolarId,

    pub headline: String,

    pub scale: f32,

    /// Ensures that auto-focused behaviour only runs once
    pub input_focused: bool,

    // context menu stuff

    // determines if context menu should close on next click
    pub context_menu: ContextMenu,

    pub settings_state: SettingsState,
    pub translucent_settings: bool,
    /// the skinning agent's MCP server, for Settings: its URL while running, or why it
    /// couldn't start (docs/AI_SKINNING.md §7.2)
    pub agent_url: Option<String>,
    pub agent_error: Option<String>,

    pub changing_key: String,

    pub hovering_tex: i32,
    pub hovering_set: i32,
    pub hovering_anim: i32,
    pub hovering_style_bone: i32,
    pub hovering_setting: Option<shared::SettingsState>,
    pub hovering_render_toggle: i32,
    pub hovering_startup_file: i32,

    // used with renderer's is_hovering_bone to determine whether a
    // bone is being hovered on either the armature window, or renderer
    pub is_hovering_bone: bool,

    pub showing_samples: bool,

    pub selected_path: String,


    pub mobile: bool,
    pub thumb_ui_tex: std::collections::HashMap<String, egui::TextureHandle>,

    pub styles_modal_size: Vec2,
    pub bones_assigned_scroll: f32,
    pub dragging_tex: bool,

    pub pending_textures: Vec<Texture>,
    pub done_pending: bool,
    pub init_pending_mouse: Vec2,
    pub is_dragging_pending: bool,
    pub atlas_image: Option<Vec2>,
    pub dragging_slice: usize,
    pub prev_pending_interp: Vec2,
    pub just_made_anim: bool,
    pub just_made_style: bool,

    // states
    pub styles_modal: bool,
    pub exiting: bool,
    pub confirmed_exit: bool,
    pub forced_modal: bool,
    pub modal: bool,
    pub polar_modal: bool,
    pub settings_modal: bool,
    pub startup_window: bool,
    pub focus_style_dropdown: bool,
    pub atlas_modal: bool,
    pub export_modal: bool,
    pub checking_update: bool,
    pub feedback_modal: bool,

    loc_strings: std::collections::HashMap<String, String>,
    default_loc_strings: std::collections::HashMap<String, String>,
    pub cursor_icon: egui::CursorIcon,
    pub last_pressed: Option<egui::Key>,
    pub recent_file_paths: Vec<String>,

    pub file_path: Arc<Mutex<Vec<PathBuf>>>,
    pub dropped_file_path: Vec<PathBuf>,
    pub file_type: Arc<Mutex<i32>>, // 1: image, 2: skf, 3: audio
    pub file_elapsed: Option<Instant>,

    pub saving: Arc<Mutex<Saving>>,
    pub save_finished: Arc<Mutex<bool>>,
    pub export_finished: Arc<Mutex<bool>>,
    pub can_quit: bool,
    pub warnings: Vec<Warning>,
    pub warnings_open: bool,
    pub save_path: Option<PathBuf>,
    pub changed_window_name: bool,

    // export options
    pub sprite_size: Vec2,
    pub sprites_per_row: i32,
    pub spritesheet_elapsed: Option<Instant>,
    pub rendered_spritesheets: Vec<Vec<RenderedFrame>>,
    pub exporting_anims: Vec<bool>,
    pub image_sequences: bool,
    pub exporting_video_type: ExportVideoType,
    pub exporting_video_encoder: ExportVideoEncoder,
    pub use_system_ffmpeg: bool,
    pub video_clear_bg: Color,
    pub anim_cycles: i32,
    pub mapped_frames: Arc<Mutex<usize>>,
    pub export_global_bounds: bool,
    pub custom_error: String,

    // used for the UpdateConfig event
    pub updated_config: Config,

    pub bone_tops: BoneTops,

    pub dragging_handles: bool,

    pub tracing: bool,
    /// Trace options (docs/AUTO_MESH.md §3). `None` takes the texture's default
    /// (`TraceOptions::for_size`) on the next trace. Density 0 is outline-only.
    pub tracing_detail: Option<f32>,
    pub tracing_padding: Option<f32>,
    pub tracing_density: Option<f32>,
    pub tracing_alpha: u8,
    /// Trace only the outline: no interior vertices, for cutting a shape out
    /// and drawing its topology by hand (docs/AUTO_MESH.md §3)
    pub tracing_outline_only: bool,

    pub pointer_on_timeline: bool,
    pub ik_img: Option<egui::TextureHandle>,
    /// the timeline's Breakdown slider, 0..1
    pub breakdown: f32,
    /// envelope copied in the bone panel, for pasting onto another bone
    pub envelope_clipboard: Option<crate::envelope::Envelope>,
    /// the renderer's bind labels from the last frame (Envelope tool)
    pub envelope_labels: Vec<EnvelopeLabel>,
    pub lock_img: Option<egui::TextureHandle>,
    pub render_points: bool,
    pub render_kites: bool,
    pub render_textures: bool,
    pub render_mesh_wf: bool,
    pub render_rects: bool,
    pub use_fallback: bool,
    pub language: String,
    pub lang_import_modal: bool,
    pub lang_input: String,
    pub flash_armature_timer: Option<Instant>,
    pub prev_selected_bone_idx: usize,
    pub edited_dragging: bool,
    pub started_edit_dragging: bool,
    pub drag_modifier: f32,
    pub selected_bone_first_time: bool,

    // last selected element (bone, anim, keyframe, etc).
    // element-dependent actions (copying/pasting, deleting, etc)
    // use this to determien which element to target
    pub last_selected: String,
    pub last_selected_frame: i32,

    pub export_style_id: usize,
    pub export_style_path: Arc<Mutex<PathBuf>>,

    // Keyframe editor stuff
    pub hovering_diamond: bool,
    pub hovering_frame: i32,
    /// the visible frame range (docs/TIMELINE.md §2)
    pub timeline_view: crate::timeline_view::TimelineView,
    /// the graph's screen x span (left, width), shared by the ruler, rows and range bar
    pub timeline_graph: (f32, f32),
    /// the range bar handle being dragged
    pub timeline_bar_drag: Option<crate::timeline_view::BarHandle>,
    /// set by Home / Shift+Home over the timeline: fit the animation (false) or the
    /// selected keys (true)
    pub timeline_fit: Option<bool>,
    /// the ruler counts seconds instead of frames
    pub timeline_seconds: bool,
    /// only the vertical offset is used: rows scroll, time is `timeline_view`
    pub timeline_offset: Vec2,
    /// the rows' scroll offset last frame; `timeline_offset` differing from it asks
    /// the rows to scroll there
    pub timeline_offset_seen: f32,
    /// the rows' visible height
    pub timeline_rows_h: f32,
    /// the label column's width (0 until first drawn)
    pub timeline_label_w: f32,
    /// property groups opened into their channels
    pub timeline_opened: Vec<(i32, crate::timeline_rows::Group)>,
    /// a box selection being dragged: its start (frame, y in the rows)
    pub timeline_box: Option<(f32, f32)>,
    /// the frame of the hovered key, whose column is highlighted
    pub timeline_hover_column: Option<i32>,
    /// the layer stack is folded away
    pub timeline_layers_folded: bool,
    /// the layer whose settings window is open
    pub layer_settings: Option<usize>,
    /// an audio clip being dragged on the timeline: (clip id, its start frame, press x)
    pub audio_drag: Option<(i32, i32, f32)>,
    /// whether the current clip drag has made its undo step
    pub audio_drag_stepped: bool,
    /// the Lip Sync window: the clip it's for, and the track being edited there
    pub lipsync_clip: Option<i32>,
    pub lipsync_draft: Option<crate::lipsync::LipSyncTrack>,
    /// the Whisper model chosen for transcribing (`transcribe::MODELS`), and the last
    /// transcription error
    pub whisper_model: Option<usize>,
    pub lipsync_error: Option<String>,
    /// the Dialog window; generated takes' audio waiting to be added; the last
    /// generation error; whether a line's text is being typed (one undo step)
    pub dialog_open: bool,
    pub pending_audio: Vec<crate::audio::AudioData>,
    pub dialog_error: Option<(i32, String)>,
    pub dialog_typing: Option<i32>,
    /// a voice being cloned in the Dialog window: its clip, its name, and whether its
    /// owner's consent is confirmed
    pub clone_draft: Option<(std::path::PathBuf, String, bool)>,
    /// Settings → Voices' wallet: its recovery words are showing; words or a secret
    /// key being typed to restore another; the last thing that went wrong
    pub wallet_words_shown: bool,
    pub wallet_restore: Option<String>,
    pub wallet_error: Option<String>,
    /// the bone panel's Shapes section is folded
    pub shapes_folded: bool,
    /// the Face Landmarks section is open
    pub landmarks_open: bool,
    /// the Face Rig panel: open, the rig shown (its root bone), the control being
    /// dragged, and the control whose menu is open
    pub face_panel_open: bool,
    pub face_panel_root: Option<i32>,
    pub face_panel_drag: Option<i32>,
    /// where the dragged control started (position, rotation) and the press point
    pub face_panel_drag_start: Option<(Vec2, f32, Vec2, egui::Pos2)>,
    /// what the drag works: move, twist, or the third channel (by mouse button)
    pub face_panel_drag_mode: crate::face_panel::DragMode,
    /// the manipulator under the pointer
    pub face_panel_hover: Option<i32>,
    /// the manipulator the toolbar's Key and Reset act on
    pub face_panel_selected: Option<i32>,
    /// picking a landmark: its name, and the vertex selection when picking started
    pub picking_landmark: Option<String>,
    pub picking_from: Vec<usize>,
    /// Generate Face's strength (0: Standard) and whether it adds visemes
    pub face_strength: f32,
    pub face_visemes: bool,
    /// the typed Scale Keys window, with its factor
    pub scale_dialog: Option<f32>,
    /// scaling the selected keys in time
    pub timeline_scale: Option<crate::timeline_rows::ScaleDrag>,
    /// `S` was pressed over the timeline: start scaling
    pub timeline_scale_start: bool,
    /// a group whose keys are about to be deleted (with `deleting_line_bone_id`)
    pub deleting_group: Option<crate::timeline_rows::Group>,
    pub dragged_keyframe: Keyframe,
    pub icon_images: Vec<egui::TextureHandle>,
    pub toolbar_icons: Vec<egui::TextureHandle>,
    pub deleting_line_bone_id: i32,
    pub deleting_line_element: AnimElement,
    pub selected_keyframes: Vec<Keyframe>,
    pub flash_warn_timer: Option<Instant>,

    pub first_startup: bool,

    pub is_unsaved: bool,
}

#[derive(serde::Deserialize, serde::Serialize, Default, PartialEq, Eq, Debug, Clone)]
pub enum ExportVideoType {
    #[default]
    None,
    Mp4,
    Gif,
}
enum_string!(ExportVideoType);

#[derive(serde::Deserialize, serde::Serialize, Default, PartialEq, Eq, Debug, Clone)]
pub enum ExportVideoEncoder {
    #[default]
    Libx264,
    AV1,
}
enum_string!(ExportVideoEncoder);

impl Ui {
    pub fn is_animating(&self, edit_mode: &EditMode, selections: &SelectionState) -> bool {
        edit_mode.anim_open && selections.anim != usize::MAX
    }

    pub fn context_id_parsed(&self) -> Vec<&str> {
        let split: Vec<&str> = self.context_menu.id.split('_').collect();
        split
    }

    /// Localization
    /// Extracts the specified text from the current language.
    /// ex: `settings_modal.user_interface.general` -> "General"
    ///
    /// All localized text *must* be from this method, as edge cases and fallbacks must be handled as well.
    pub fn loc(&self, str: &str) -> String {
        // get token from current lang
        let result = self.loc_strings.get(str);
        if let Some(string) = result {
            return string.to_string();
        }

        // get token from default lang, if current lang failed and fallback is enabled
        if self.use_fallback {
            let result = self.default_loc_strings.get(str);
            if let Some(string) = result {
                return string.to_string();
            }
        }

        // return token itself, so localizers know what's missing
        str.to_string()
    }
    pub fn init_empty_loc(&mut self) {
        self.loc_strings.insert("".to_string(), "".to_string());
    }

    pub fn init_lang(&mut self, bytes: &[u8], str: &str) -> String {
        let serialize = if bytes.len() != 0 {
            serde_json::from_slice(bytes)
        } else {
            serde_json::from_str(str)
        };

        match serialize {
            Ok(json) => {
                let loc_strings = &mut self.loc_strings;
                *loc_strings = std::collections::HashMap::default();
                utils::flatten_json(&json, "".to_string(), loc_strings, "".to_string());
                self.loc_strings.insert("".to_string(), "".to_string());
            }
            Err(e) => {
                return e.to_string();
            }
        }

        "".to_string()
    }

    pub fn init_default_lang(&mut self, lang_json: serde_json::Value) {
        let loc_strings = &mut self.default_loc_strings;
        utils::flatten_json(&lang_json, "".to_string(), loc_strings, "".to_string());
        self.default_loc_strings
            .insert("".to_string(), "".to_string());
    }
}

#[derive(serde::Deserialize, serde::Serialize, Default, PartialEq, Eq, Debug, Clone)]
pub enum UiLayout {
    #[default]
    Split,
    Right,
    Left,
}

enum_string!(UiLayout);

#[derive(Deserialize, Serialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum EdgeStyle {
    #[default]
    Dotted,
    Dashed,
    Solid,
}

impl EdgeStyle {
    /// On/off lengths of the pattern, in screen px. `None` for solid.
    pub fn pattern(self) -> Option<(u32, u32)> {
        match self {
            EdgeStyle::Dotted => Some((2, 3)),
            EdgeStyle::Dashed => Some((6, 4)),
            EdgeStyle::Solid => None,
        }
    }
}

#[derive(Deserialize, Serialize, Clone)]
#[serde(default)]
pub struct Config {
    pub ui_scale: f32,
    pub gridline_gap: i32,
    pub skip_startup: bool,
    pub autosave_frequency: i32,
    pub exact_bone_select: bool,
    pub gridline_front: bool,
    pub keep_tex_str: bool,
    pub edit_while_playing: bool,
    pub layout: UiLayout,
    pub pixel_magnification: i32,
    pub center_point_radius: f32,
    pub transform_rot_radius: f32,
    pub rot_snap_step: f32,
    pub bone_translucency: f32,
    /// Draw textured bones as attachments (small dot + line to parent) instead of full bones
    pub attachment_display: bool,
    /// Mesh edges (docs/MESH_DISPLAY.md §2): pattern, width in screen px, and
    /// a faint dark outline so they read on light and dark art
    pub mesh_edge_style: EdgeStyle,
    pub mesh_edge_width: f32,
    pub mesh_edge_outline: bool,
    /// Color the selected bind's vertices by row hue and weight (MESH_DISPLAY.md §3)
    pub bind_weight_colors: bool,
    /// Mesh vertex markers' size, relative to bone center points
    pub mesh_vert_size: f32,
    /// The skinning agent's MCP server (docs/AI_SKINNING.md §7.2): on, its first port,
    /// its bearer token (made on first run), and read-only (looking tools only)
    pub agent_access: bool,
    pub agent_port: u16,
    pub agent_token: String,
    pub agent_read_only: bool,
    /// Voice generation (docs/LIP_SYNC.md §8): the Kokoro model
    /// (`voice::KOKORO_MODELS`), and what runs the Chatterbox helper (`uv`, or a Python)
    pub kokoro_model: usize,
    pub chatterbox_runner: String,
    /// hosted voices (hvym-img-tools' `tts`, docs/LIP_SYNC.md §8.2): the service's
    /// base URL (blank: the default) and API key
    pub hosted_endpoint: String,
    pub hosted_key: String,
    /// paying for them from the wallet (§8.3): on, at most this much a window, and
    /// on which Stellar network (blank: public)
    pub hosted_autopay: bool,
    pub hosted_max_price: f64,
    pub stellar_network: String,

    #[serde(skip)]
    pub colors: ColorConfig,
    #[serde(skip)]
    pub keys: KeyboardConfig,
}

#[derive(Deserialize, Serialize, Clone)]
#[serde(default)]
pub struct ColorConfig {
    pub main: Color,
    pub light_accent: Color,
    pub dark_accent: Color,
    pub text: Color,
    pub frameline: Color,
    pub gradient: Color,
    pub background: Color,
    pub gridline: Color,
    pub center_point: Color,
    pub inactive_center_point: Color,
    pub link: Color,
    pub warning_text: Color,
    pub inverse_kinematics: Color,
    pub meshdef: Color,
    pub texture: Color,
    pub ik_target: Color,
    pub transform_rings: Color,
    pub mesh_base: Color,
    pub mesh_edge: Color,
    pub bound_vert: Color,
    pub attachment_point: Color,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            ui_scale: default_one(),
            colors: ColorConfig::default(),
            keys: KeyboardConfig::default(),
            gridline_gap: gridline_default(),
            skip_startup: false,
            autosave_frequency: 5,
            exact_bone_select: false,
            gridline_front: false,
            keep_tex_str: false,
            layout: UiLayout::Split,
            edit_while_playing: false,
            pixel_magnification: 1,
            center_point_radius: 0.015,
            transform_rot_radius: 0.08,
            rot_snap_step: 22.5,
            bone_translucency: 0.25,
            attachment_display: false,
            mesh_edge_style: EdgeStyle::Dotted,
            mesh_edge_width: 1.,
            mesh_edge_outline: true,
            bind_weight_colors: true,
            mesh_vert_size: 1.,
            agent_access: true,
            agent_port: 0,
            agent_token: String::new(),
            agent_read_only: false,
            kokoro_model: 0,
            chatterbox_runner: String::new(),
            hosted_endpoint: String::new(),
            hosted_key: String::new(),
            hosted_autopay: false,
            hosted_max_price: 1.,
            stellar_network: String::new(),
        }
    }
}

impl Default for ColorConfig {
    fn default() -> Self {
        ColorConfig {
            // Keyternity's teal, from the app icon (#014b6b), at the lightness of
            // SkelForm's purples; see `retire_skelform_purples`
            main: Color::new(25, 40, 46, 255),
            light_accent: Color::new(28, 67, 84, 255),
            dark_accent: Color::new(36, 57, 66, 255),
            text: Color::new(180, 180, 180, 255),
            frameline: Color::new(48, 116, 145, 255),
            gradient: Color::new(19, 32, 37, 255),
            background: Color::new(50, 50, 50, 255),
            gridline: Color::new(128, 128, 128, 255),
            center_point: Color::new(0, 255, 0, 175),
            inactive_center_point: Color::new(0, 255, 0, 50),
            link: Color::new(163, 206, 224, 255),
            warning_text: Color::new(214, 168, 0, 0),
            meshdef: Color::new(0, 125, 20, 255),
            texture: Color::new(200, 200, 200, 255),
            inverse_kinematics: Color::new(188, 188, 0, 255),
            ik_target: Color::new(90, 90, 150, 255),
            // canvas highlights in the icon's brown (#a1632c), brightened
            transform_rings: Color::new(240, 153, 76, 255),
            mesh_base: Color::new(0, 255, 0, 255),
            mesh_edge: Color::new(170, 255, 170, 230),
            bound_vert: Color::new(217, 128, 51, 255),
            attachment_point: Color::new(255, 210, 0, 255),
        }
    }
}

impl ColorConfig {
    /// Swap colours still at SkelForm's purple defaults for Keyternity's. Saved
    /// settings override defaults, so without this anyone who ran Keyternity
    /// before the palette change would keep the purples. Colours someone changed
    /// are left alone.
    pub fn retire_skelform_purples(&mut self) {
        let new = ColorConfig::default();
        macro_rules! swap {
            ($field:ident, $r:expr, $g:expr, $b:expr) => {
                if self.$field == Color::new($r, $g, $b, 255) {
                    self.$field = new.$field;
                }
            };
        }
        swap!(main, 32, 25, 46);
        swap!(light_accent, 65, 46, 105);
        swap!(dark_accent, 44, 36, 64);
        swap!(frameline, 80, 60, 130);
        swap!(gradient, 28, 20, 42);
        swap!(link, 193, 165, 221);
        swap!(transform_rings, 173, 123, 255);
        swap!(bound_vert, 184, 110, 251);
    }
}

#[derive(serde::Deserialize, serde::Serialize, Clone)]
#[serde(default)]
pub struct KeyboardConfig {
    pub next_anim_frame: egui::KeyboardShortcut,
    pub prev_anim_frame: egui::KeyboardShortcut,
    pub next_keyframe: egui::KeyboardShortcut,
    pub prev_keyframe: egui::KeyboardShortcut,
    pub zoom_in_camera: egui::KeyboardShortcut,
    pub zoom_out_camera: egui::KeyboardShortcut,
    pub undo: egui::KeyboardShortcut,
    pub redo: egui::KeyboardShortcut,
    pub save: egui::KeyboardShortcut,
    pub save_as: egui::KeyboardShortcut,
    pub export: egui::KeyboardShortcut,
    pub open: egui::KeyboardShortcut,
    pub cancel: egui::KeyboardShortcut,
    pub delete: egui::KeyboardShortcut,
    pub polar_yes: egui::KeyboardShortcut,
    pub copy: egui::KeyboardShortcut,
    pub paste: egui::KeyboardShortcut,
    pub transform_move: egui::KeyboardShortcut,
    pub transform_rotate: egui::KeyboardShortcut,
    pub transform_scale: egui::KeyboardShortcut,
    pub toggle_animation: egui::KeyboardShortcut,
    pub edit_modifier: egui::KeyboardShortcut,
    pub toggle_edit_pivot: egui::KeyboardShortcut,
    pub edit_snap: egui::KeyboardShortcut,
    pub timeline_zoom_mode: egui::KeyboardShortcut,
    pub play_animation: egui::KeyboardShortcut,
    pub next_bone: egui::KeyboardShortcut,
    pub prev_bone: egui::KeyboardShortcut,
    pub toggle_bone_fold: egui::KeyboardShortcut,
    pub toggle_edit_vertices: egui::KeyboardShortcut,
    pub tool_pan: egui::KeyboardShortcut,
    pub tool_eraser: egui::KeyboardShortcut,
    pub tool_envelope: egui::KeyboardShortcut,
    pub tool_motion_path: egui::KeyboardShortcut,
    pub tool_paint_weights: egui::KeyboardShortcut,
    pub insert_keyframe: egui::KeyboardShortcut,
    pub insert_keyframe_all: egui::KeyboardShortcut,
    pub delete_keyframe: egui::KeyboardShortcut,
    pub tool_pen: egui::KeyboardShortcut,
    pub extrude_bone: egui::KeyboardShortcut,
    pub fit_view: egui::KeyboardShortcut,
}

pub trait Display {
    fn display(self) -> String;
}

impl Display for egui::KeyboardShortcut {
    /// Return this shortcut as a presentable string.
    fn display(self) -> String {
        let mut str: Vec<String> = self
            .format(&egui::ModifierNames::SYMBOLS, cfg!(target_os = "macos"))
            .chars()
            .map(|c| c.to_string())
            .collect();

        // replace mod sybols with names for now, since egui default font doesn't have them
        for key in &mut str {
            *key = key.replace("⌥", "Option ");
            *key = key.replace("⌘", "⌘ ");
            *key = key.replace("⌃", "Ctrl ");
            *key = key.replace("⇧", "Shift ");
        }

        // ignore key if it's F30 (designated 'nothing' key)
        if str.len() == 4 && str[1] == "F" && str[2] == "3" && str[3] == "0" {
            return str[0].clone();
        }

        str.join("")
    }
}

impl Display for egui::Key {
    fn display(self) -> String {
        match self {
            egui::Key::F31 => "M1",
            egui::Key::F32 => "M2",
            egui::Key::F33 => "M3",
            egui::Key::F34 => "M4",
            egui::Key::F35 => "M5",
            _ => self.symbol_or_name(),
        }
        .to_string()
    }
}

macro_rules! regular_key {
    ($key:expr) => {
        egui::KeyboardShortcut::new(egui::Modifiers::NONE, $key)
    };
}

macro_rules! shortcut_key {
    ($mod:expr, $key:expr) => {
        egui::KeyboardShortcut::new($mod, $key)
    };
}

impl Default for KeyboardConfig {
    #[rustfmt::skip]
    fn default() -> Self {
        KeyboardConfig {
            next_anim_frame:      regular_key!(egui::Key::F),
            prev_anim_frame:      regular_key!(egui::Key::D),
            next_keyframe:        shortcut_key!(egui::Modifiers::SHIFT, egui::Key::F),
            prev_keyframe:        shortcut_key!(egui::Modifiers::SHIFT, egui::Key::D),
            zoom_in_camera:       regular_key!(egui::Key::Equals),
            zoom_out_camera:      regular_key!(egui::Key::Minus),
            cancel:               regular_key!(egui::Key::Escape),
            delete:               regular_key!(egui::Key::Backspace),
            polar_yes:            regular_key!(egui::Key::Space),
            undo:                 shortcut_key!(egui::Modifiers::COMMAND, egui::Key::Z),
            redo:                 shortcut_key!(egui::Modifiers::COMMAND, egui::Key::Y),
            save:                 shortcut_key!(egui::Modifiers::COMMAND, egui::Key::S),
            save_as:              shortcut_key!(egui::Modifiers::SHIFT, egui::Key::S),
            export:               shortcut_key!(egui::Modifiers::COMMAND, egui::Key::E),
            open:                 shortcut_key!(egui::Modifiers::COMMAND, egui::Key::O),
            copy:                 shortcut_key!(egui::Modifiers::COMMAND, egui::Key::C),
            paste:                shortcut_key!(egui::Modifiers::COMMAND, egui::Key::V),
            timeline_zoom_mode:   shortcut_key!(egui::Modifiers::COMMAND, egui::Key::F30),
            transform_move:       regular_key!(egui::Key::Q),
            transform_rotate:     regular_key!(egui::Key::W),
            transform_scale:      regular_key!(egui::Key::E),
            toggle_animation:     regular_key!(egui::Key::A),
            edit_modifier:        shortcut_key!(egui::Modifiers::SHIFT, egui::Key::F30),
            edit_snap:            shortcut_key!(egui::Modifiers::COMMAND, egui::Key::F30),
            toggle_edit_pivot:    regular_key!(egui::Key::R),
            play_animation:       regular_key!(egui::Key::Space),
            next_bone:            regular_key!(egui::Key::Z),
            prev_bone:            regular_key!(egui::Key::X),
            toggle_bone_fold:     regular_key!(egui::Key::C),
            toggle_edit_vertices: regular_key!(egui::Key::V),
            tool_pan:             regular_key!(egui::Key::H),
            tool_eraser:          shortcut_key!(egui::Modifiers::SHIFT, egui::Key::K),
            tool_envelope:        shortcut_key!(egui::Modifiers::SHIFT, egui::Key::E),
            tool_paint_weights:   shortcut_key!(egui::Modifiers::SHIFT, egui::Key::W),
            tool_motion_path:     regular_key!(egui::Key::M),
            insert_keyframe:      regular_key!(egui::Key::I),
            insert_keyframe_all:  shortcut_key!(egui::Modifiers::SHIFT, egui::Key::I),
            delete_keyframe:      shortcut_key!(egui::Modifiers::ALT, egui::Key::I),
            tool_pen:             regular_key!(egui::Key::K),
            extrude_bone:         regular_key!(egui::Key::B),
            fit_view:             regular_key!(egui::Key::Home),
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Default, Debug)]
#[serde(default)]
pub struct Visuals {
    pub tex: String,
    #[serde(default = "default_tint")]
    pub tint: TintColor,
    pub zindex: i32,
    pub pivot_pos: Vec2,
    pub pivot_rot: f32,
    #[serde(default = "default_scale")]
    pub pivot_scale: Vec2,

    // mesh data
    #[serde(default, skip_serializing_if = "are_verts_empty")]
    pub vertices: Vec<Vertex>,
    #[serde(default, skip_serializing_if = "are_indices_empty")]
    pub indices: Vec<u32>,
    #[serde(default, skip_serializing_if = "are_weights_empty")]
    pub binds: Vec<BoneBind>,
    /// shapes (morph targets), offsets by vertex index
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shapes: Vec<MeshShape>,
    /// the landmark map, points by vertex index
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face_map: Option<FaceMap>,

    #[serde(skip_deserializing)]
    pub init_tex: String,
    #[serde(skip_deserializing)]
    pub init_tint: TintColor,
    #[serde(skip_deserializing)]
    pub init_zindex: i32,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Default, Debug)]
#[serde(default)]
pub struct Physics {
    #[serde(skip_serializing_if = "is_vec2_max")]
    pub global_pos: Vec2,
    #[serde(skip_serializing_if = "is_max")]
    pub global_rot: f32,
    #[serde(skip_serializing_if = "is_vec2_max")]
    pub global_scale: Vec2,

    #[serde(skip_serializing_if = "is_max")]
    pub pos_damping: f32,
    #[serde(skip_serializing_if = "is_max")]
    pub scale_damping: f32,
    #[serde(skip_serializing_if = "is_max")]
    pub rot_damping: f32,

    #[serde(skip_serializing_if = "is_max")]
    pub pos_ratio: f32,
    #[serde(skip_serializing_if = "is_max")]
    pub scale_ratio: f32,

    #[serde(skip_serializing_if = "is_max")]
    pub global_orbit: f32,
    #[serde(skip_serializing_if = "is_max")]
    pub global_orbit_diff: f32,
    #[serde(skip_serializing_if = "is_max")]
    pub global_orbit_vel: f32,

    #[serde(skip_serializing_if = "is_max")]
    pub sway: f32,
    #[serde(skip_serializing_if = "is_max")]
    pub rot_bounce: f32,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Default, Debug)]
#[serde(default)]
pub struct Bone {
    pub id: i32,
    pub name: String,
    pub parent_id: i32,
    #[serde(skip)]
    pub tex: String,
    #[serde(skip)]
    pub tint: TintColor,
    #[serde(skip)]
    pub pivot_pos: Vec2,
    #[serde(skip)]
    pub pivot_rot: f32,
    #[serde(default = "default_scale", skip)]
    pub pivot_scale: Vec2,
    #[serde(skip)]
    pub zindex: i32,
    pub pos: Vec2,
    pub scale: Vec2,
    pub rot: f32,
    /// Distance from the head to the tail, along local +x (px); 0 is a point bone.
    /// Setup pose only, not animatable (docs/ENVELOPES.md §2)
    #[serde(skip_serializing_if = "is_zero")]
    pub length: f32,
    #[serde(skip_serializing_if = "is_false")]
    pub hidden: bool,

    /// IK constraint with this bone as the tip (docs/IK.md)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ik: Option<IkConstraint>,

    #[serde(skip)]
    pub phys_global_pos: Vec2,
    #[serde(skip)]
    pub phys_pos_damping: f32,
    #[serde(skip)]
    pub phys_pos_ratio: f32,

    #[serde(skip)]
    pub phys_global_rot: f32,
    #[serde(skip)]
    pub phys_global_orbit: f32,
    #[serde(skip)]
    pub phys_global_orbit_diff: f32,
    #[serde(skip)]
    pub phys_global_orbit_vel: f32,
    #[serde(skip)]
    pub phys_rot_damping: f32,
    #[serde(skip)]
    pub phys_sway: f32,
    #[serde(skip)]
    pub phys_rot_bounce: f32,

    #[serde(skip)]
    pub phys_global_scale: Vec2,
    #[serde(skip)]
    pub phys_scale_damping: f32,
    #[serde(skip)]
    pub phys_scale_ratio: f32,

    // todo:
    // these should be private, but that upsets
    // default constructor for some reason
    #[serde(skip_deserializing)]
    pub init_pos: Vec2,
    #[serde(skip_deserializing)]
    pub init_rot: f32,
    #[serde(skip_deserializing)]
    pub init_scale: Vec2,
    #[serde(skip_serializing_if = "is_false", skip_deserializing)]
    pub init_hidden: bool,

    #[serde(default = "default_neg_one")]
    pub physics_id: i32,
    #[serde(default = "default_neg_one")]
    pub visuals_id: i32,

    #[serde(skip)]
    pub vertices: Vec<Vertex>,
    #[serde(skip)]
    pub verts_edited: bool,
    #[serde(skip)]
    pub indices: Vec<u32>,
    #[serde(skip)]
    pub binds: Vec<BoneBind>,
    /// shapes (morph targets) on this mesh (docs/LIP_SYNC.md §4)
    #[serde(skip)]
    pub shapes: Vec<MeshShape>,
    /// a face-rig control: this helper bone drives shapes (docs/LIP_SYNC.md §6.5)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face_control: Option<FaceControl>,
    /// the mouth this bone hosts: which viseme each sound shows, and how each is posed
    /// (docs/LIP_SYNC.md §6.2). Without one, lip sync fills one in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mouth_rig: Option<crate::lipsync::MouthRig>,
    /// the face's landmark map, for generating shapes (docs/LIP_SYNC.md §6.7)
    #[serde(skip)]
    pub face_map: Option<FaceMap>,

    #[serde(skip)]
    pub folded: bool,
    #[serde(skip)]
    pub ik_folded: bool,
    #[serde(skip)]
    pub meshdef_folded: bool,
    #[serde(skip)]
    pub effects_folded: bool,
    #[serde(skip)]
    pub phys_folded: bool,
    #[serde(skip)]
    pub world_verts: Vec<Vertex>,
    #[serde(skip)]
    pub locked: bool,
    #[serde(skip)]
    pub group_color: Color,
    #[serde(skip)]
    pub anim_folded: bool,
    /// Bind Pose helper: id of the mesh bone it serves (see `bind_pose.rs`).
    /// Editor-only; saved in editor.json.
    #[serde(skip)]
    pub bind_owner: Option<i32>,
    /// This mesh uses Bind Pose skinning (see `bind_pose.rs`). Editor-only; saved in editor.json.
    #[serde(skip)]
    pub bind_pose: bool,

    // envelope skinning (docs/ENVELOPES.md, `skin.rs`); editor-only, saved in editor.json
    /// this bone's own envelope; None uses the default (§5)
    #[serde(skip)]
    pub envelope: Option<crate::envelope::Envelope>,
    /// mesh: weights follow the envelopes live
    #[serde(skip)]
    pub envelope_weights: bool,
    /// mesh: most bones per vertex; 0 is the default
    #[serde(skip)]
    pub max_influences: u32,
    /// mesh: vertices weighted by hand, which recomputing leaves alone
    #[serde(skip)]
    pub locked_verts: Vec<u32>,
    /// mesh: vertices outside every envelope at the last recompute
    #[serde(skip)]
    pub skin_outside: Vec<u32>,
    /// mesh: inputs of the last recompute (`skin::maintain`)
    #[serde(skip)]
    pub skin_sig: u64,
    #[serde(skip)]
    pub envelope_open: bool,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Default, Debug)]
#[serde(default)]
pub struct BoneBind {
    #[serde(default = "default_neg_one")]
    pub bone_id: i32,
    pub is_path: bool,
    pub verts: Vec<BoneBindVert>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Default, Debug)]
#[serde(default)]
pub struct BoneBindVert {
    pub id: i32,
    pub weight: f32,
}

#[derive(serde::Serialize, serde::Deserialize, Default)]
#[serde(default)]
pub struct EditorStyle {
    pub active: bool,
}

#[derive(serde::Serialize, serde::Deserialize, Default)]
#[serde(default)]
pub struct EditorOptions {
    pub camera: Camera,
    pub bones: Vec<EditorBone>,
    pub styles: Vec<EditorStyle>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cameras: Vec<crate::render_camera::RenderCamera>,
    /// the last Frame Sequence export's options
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sequence_export: Option<crate::export_sequence::SequenceOptions>,
}

#[derive(serde::Serialize, serde::Deserialize, Default)]
#[serde(default)]
pub struct EditorBone {
    pub folded: bool,
    pub ik_folded: bool,
    pub meshdef_folded: bool,
    pub effects_folded: bool,
    pub locked: bool,
    #[serde(default = "default_0_alpha")]
    pub group_color: Color,
    pub anim_folded: bool,
    #[serde(default = "default_neg_one", skip_serializing_if = "is_neg_one")]
    pub bind_owner: i32,
    #[serde(skip_serializing_if = "is_false")]
    pub bind_pose: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub envelope: Option<crate::envelope::Envelope>,
    #[serde(skip_serializing_if = "is_false")]
    pub envelope_weights: bool,
    #[serde(skip_serializing_if = "is_u32_zero")]
    pub max_influences: u32,
    /// vertex indices
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub locked_verts: Vec<u32>,
}

/// A bind's label on its bone's envelope (Envelope tool): where (screen px), which bind
/// of the selected mesh, its text, and whether it's the bind selected in the panel.
#[derive(Clone, Debug, PartialEq)]
pub struct EnvelopeLabel {
    pub pos: Vec2,
    pub bind: usize,
    pub text: String,
    pub selected: bool,
}

/// A field of a bone's envelope, for `Events::EditEnvelope`.
#[derive(Clone, Copy, PartialEq, Debug, FromRepr)]
#[repr(usize)]
pub enum EnvelopeField {
    Deform,
    HeadInner,
    HeadOuter,
    TailInner,
    TailOuter,
    Falloff,
    Absolute,
}

/// Which way an IK chain turns at its joints (docs/IK.md §3.3).
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, Default, PartialEq, Debug, EnumString, FromRepr,
)]
#[repr(i32)]
pub enum IkBend {
    #[default]
    AsDrawn,
    Clockwise,
    CounterClockwise,
}
enum_string!(IkBend);

/// An IK constraint, stored on its tip bone (docs/IK.md §2).
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct IkConstraint {
    /// Bone the tip's head reaches for; -1 for none.
    pub target_id: i32,
    /// How many of the tip's ancestors the solver turns.
    pub chain: u32,
    pub bend: IkBend,
    /// 0..1: blend from the animated pose to the solved one.
    pub weight: f32,
    /// The tip takes the target's world rotation.
    pub copy_rotation: bool,
    /// Off: the chain shows its animated pose, for editing its rest layout.
    pub enabled: bool,
}

impl Default for IkConstraint {
    fn default() -> Self {
        IkConstraint {
            target_id: -1,
            chain: 1,
            bend: IkBend::AsDrawn,
            weight: 1.,
            copy_rotation: false,
            enabled: true,
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Default)]
#[serde(default)]
pub struct Armature {
    pub bones: Vec<Bone>,
    #[serde(default, skip_serializing_if = "are_anims_empty")]
    pub animations: Vec<Animation>,
    pub styles: Vec<Style>,
    #[serde(skip)]
    pub tex_data: Vec<TextureData>,
    /// audio files the rig carries (decoded), for animations' dialog clips
    #[serde(skip)]
    pub audio: Vec<crate::audio::AudioData>,
    /// voices cloned from reference clips, for Chatterbox (docs/LIP_SYNC.md §8.2)
    #[serde(skip)]
    pub voices: Vec<crate::dialog::ClonedVoice>,
    #[serde(skip)]
    pub animated_bones: Vec<Bone>,
    /// seconds on the editor's clock while playing, for free-running loops
    /// (docs/TIMELINE.md §5.7); `None` plays them in the animation's own time
    #[serde(skip)]
    pub clock: Option<f32>,
    /// render cameras (docs/FRAME_SEQUENCES.md §4); editor-only, saved in editor.json
    #[serde(skip)]
    pub cameras: Vec<crate::render_camera::RenderCamera>,
}

impl Armature {
    pub fn find_bone_mut(&mut self, id: i32) -> Option<&mut Bone> {
        self.bones.iter_mut().find(|b| b.id == id)
    }

    pub fn set_bone_tex(
        &mut self,
        bone_id: i32,
        new_tex_str: String,
        selected_anim: usize,
        selected_frame: i32,
    ) {
        if selected_anim == usize::MAX || selected_frame == -1 {
            let bone_mut = self.bones.iter_mut().find(|b| b.id == bone_id).unwrap();

            // set default pivot fields if bone was previously untextured
            if bone_mut.tex == "" {
                bone_mut.pivot_scale = Vec2::new(1., 1.);
                bone_mut.tint = default_tint();
            }

            bone_mut.tex = new_tex_str;
            let new_tex = self.tex_of(bone_id);
            if new_tex == None {
                return;
            }
            let new_size = new_tex.unwrap().size;

            let bone = self.bones.iter().find(|b| b.id == bone_id).unwrap().clone();
            if !bone.verts_edited {
                let bone_mut = self.bones.iter_mut().find(|b| b.id == bone_id).unwrap();
                (bone_mut.vertices, bone_mut.indices) = renderer::create_tex_rect(&new_size);
            }
        } else {
            let tx = AnimElement::Texture;
            let bone = self.bones.iter().find(|b| b.id == bone_id).unwrap();

            // record texture change in animation
            let anim = &mut self.animations[selected_anim];
            let kf = anim
                .check_if_in_keyframe(bone_id, selected_frame, tx.clone())
                .1;
            anim.keyframes[kf].value_str = new_tex_str;

            // add 0th keyframe if that wasn't the selected frame
            if selected_frame != 0 {
                let (existed, frame) = anim.check_if_in_keyframe(bone_id, 0, tx.clone());
                if !existed {
                    anim.keyframes[frame].value_str = bone.tex.clone();
                }
            }
        }
    }

    pub fn new_bone(&mut self, id: i32) -> (Bone, usize) {
        let mut parent_id = -1;
        if self.bones.iter().find(|b| b.id == id) != None {
            parent_id = self.bones.iter().find(|b| b.id == id).unwrap().parent_id;
        }
        let ids = self.bones.iter().map(|a| a.id).collect();

        // set highest zindex so far
        let mut highest_zindex = 0;
        for bone in &self.bones {
            highest_zindex = highest_zindex.max(bone.zindex);
        }

        let new_bone = Bone {
            name: "New Bone".to_string(),
            parent_id,
            id: generate_id(ids),
            scale: Vec2 { x: 1., y: 1. },
            zindex: highest_zindex + 1,
            tint: default_tint(),
            group_color: Color::new(0, 0, 0, 0),
            pivot_scale: Vec2::new(1., 1.),
            ..Default::default()
        };
        if id == -1 {
            self.bones.push(new_bone.clone());
        } else {
            // add new bone below targeted one, keeping in mind its children
            for i in 0..self.bones.len() {
                if self.bones[i].id != id {
                    continue;
                }

                let mut children = vec![];
                crate::armature_window::get_all_children(
                    &self.bones,
                    &mut children,
                    &self.bones[i],
                );
                let idx = i + children.len() + 1;
                self.bones.insert(idx, new_bone.clone());
                return (new_bone, idx);
            }
        }
        (new_bone, self.bones.len() - 1)
    }

    // runtime: core animation logic
    pub fn animate(
        &mut self,
        anim_idx: usize,
        anim_frame: i32,
        og_bones: Option<&Vec<Bone>>,
    ) -> Vec<Bone> {
        let bones = if og_bones != None {
            og_bones.unwrap().clone()
        } else {
            self.bones.clone()
        };

        // Base as it always was, then each playing layer (docs/TIMELINE.md §5.2)
        let ctx = crate::layers::Ctx { anims: &self.animations, clock: self.clock };
        crate::layers::pose_in(&self.animations[anim_idx], &ctx, &bones, anim_frame)
    }

    pub fn interpolate_keyframes(
        &self,
        anim_id: usize,
        bone_id: i32,
        element: AnimElement,
        default: f32,
        frame: i32,
    ) -> f32 {
        let keyframes = &self.animations[anim_id].keyframes;
        let mut prev = utils::get_prev_frame(frame, keyframes, bone_id, &element);
        let mut next = keyframes
            .iter()
            .position(|kf| kf.frame > frame && kf.bone_id == bone_id && kf.element == element)
            .unwrap_or(usize::MAX);

        // ensure prev and next are pointing somewhere
        if prev == usize::MAX {
            prev = next;
        }
        if next == usize::MAX {
            next = prev;
        }

        if prev == usize::MAX && next == usize::MAX {
            return default;
        }

        utils::interp(
            frame - keyframes[prev].frame,
            keyframes[next].frame - keyframes[prev].frame,
            keyframes[prev].value,
            keyframes[next].value,
            keyframes[next].start_handle,
            keyframes[next].end_handle,
        )
    }

    pub fn get_all_parents(&self, is_anim: bool, bone_id: i32) -> Vec<Bone> {
        let bones = if is_anim {
            &self.animated_bones
        } else {
            &self.bones
        };

        let bone = bones.iter().find(|b| b.id == bone_id).unwrap().clone();

        // add own bone temporarily
        let mut parents: Vec<Bone> = vec![bone];

        while parents.last().unwrap().parent_id != -1 {
            let id = parents.last().unwrap().parent_id;
            let parent = bones.iter().find(|b| b.id == id);
            parents.push(parent.unwrap().clone());
        }

        // remove own bone from list
        parents.remove(0);

        parents
    }

    /// Every bone's world transform in the setup pose, without IK.
    pub fn fk_world(&self) -> Vec<Bone> {
        let mut world = self.bones.clone();
        renderer::inheritance(&mut world, std::collections::HashMap::new(), &vec![]);
        world
    }

    /// After `bone_id` is reparented, set its local position, rotation and scale so it
    /// keeps `world`, its world transform from before. Parent rotation, scale and flips
    /// are all accounted for, so neither the bone nor its children move.
    pub fn keep_world(&mut self, bone_id: i32, world: &Bone) {
        let fk = self.fk_world();
        let Some(parent_id) = self.bones.iter().find(|b| b.id == bone_id).map(|b| b.parent_id) else { return };
        let (pos, rot, scale) = match fk.iter().find(|b| b.id == parent_id) {
            Some(p) if p.scale.x != 0. && p.scale.y != 0. => bind_pose::local_at(p, world),
            Some(_) => return,
            None => (world.pos, world.rot, world.scale),
        };
        let bone = self.find_bone_mut(bone_id).unwrap();
        (bone.pos, bone.rot, bone.scale) = (pos, rot, scale);
    }

    pub fn new_animation(&mut self) {
        let ids = self.animations.iter().map(|a| a.id).collect();
        self.animations.push(Animation {
            name: "".to_string(),
            id: generate_id(ids),
            keyframes: vec![],
            fps: 60,
            ..Default::default()
        });
    }

    pub fn tex_of(&self, bone_id: i32) -> Option<&Texture> {
        let bone = self.bones.iter().find(|bone| bone.id == bone_id);
        if bone == None {
            return None;
        }
        for style in &self.styles {
            if !style.active {
                continue;
            }
            if let Some(tex) = style.textures.iter().find(|t| t.name == bone.unwrap().tex) {
                return Some(tex);
            }
        }
        None
    }

    pub fn anim_tex_of(&self, bone_id: i32) -> Option<&Texture> {
        let bone = self.animated_bones.iter().find(|bone| bone.id == bone_id);
        if bone == None {
            return None;
        }
        for style in &self.styles {
            if !style.active {
                continue;
            }
            if let Some(tex) = style.textures.iter().find(|t| t.name == bone.unwrap().tex) {
                return Some(tex);
            }
        }
        None
    }

    pub fn is_bone_folded(&self, bone_id: i32) -> bool {
        let mut nb = self.bones.iter().find(|b| b.id == bone_id).unwrap();
        while nb.parent_id != -1 {
            let id = nb.parent_id;
            nb = self.bones.iter().find(|bo| bo.id == id).unwrap();
            if nb.folded {
                return true;
            }
        }

        false
    }

    pub fn tex_data(&self, tex: &Texture) -> Option<&TextureData> {
        self.tex_data.iter().find(|d| d.id == tex.data_id)
    }

    pub fn sel_style(&self, selections: &SelectionState) -> Option<&Style> {
        self.styles.iter().find(|s| s.id == selections.style_id)
    }

    pub fn sel_style_mut(&mut self, selections: &SelectionState) -> Option<&mut Style> {
        self.styles.iter_mut().find(|s| s.id == selections.style_id)
    }

    pub fn sel_anim(&self, selection: &SelectionState) -> Option<&Animation> {
        if selection.anim > self.animations.len() {
            return None;
        }
        Some(&self.animations[selection.anim as usize])
    }

    pub fn sel_anim_mut(&mut self, selections: &SelectionState) -> Option<&mut Animation> {
        if selections.anim > self.animations.len() {
            return None;
        }
        Some(&mut self.animations[selections.anim as usize])
    }

    // return selected bone based on first bone_ids
    pub fn sel_bone(&self, selections: &SelectionState) -> Option<&Bone> {
        if selections.bone_idx != usize::MAX {
            if selections.bone_idx < self.bones.len() {
                let id = selections.bone_ids[0];
                return Some(&self.bones.iter().find(|bone| bone.id == id).unwrap());
            } else if self.bones.len() > 0 {
                // safeguard: select first bone
                return Some(&self.bones[0]);
            }
        }
        None
    }

    pub fn sel_bone_mut(&mut self, selections: &SelectionState) -> Option<&mut Bone> {
        if selections.bone_idx != usize::MAX {
            if selections.bone_idx < self.bones.len() {
                let id = selections.bone_ids[0];
                return Some(self.bones.iter_mut().find(|bone| bone.id == id).unwrap());
            } else if self.bones.len() > 0 {
                // safeguard: select first bone
                return Some(&mut self.bones[0]);
            }
        }
        None
    }

    pub fn get_propagated_hidden(&self) -> std::collections::HashMap<i32, bool> {
        let mut hiddens: std::collections::HashMap<i32, bool> = Default::default();
        let bones = &self.animated_bones;
        for b in 0..bones.len() {
            let bone = &bones[b];
            let mut hidden = bone.hidden;

            let parent_id = bone.parent_id;
            if parent_id == -1 {
                hiddens.insert(bone.id, hidden);
                continue;
            }
            let parent = *hiddens.get(&bone.parent_id).unwrap();
            hidden |= parent;

            hiddens.insert(bone.id, hidden);
        }
        hiddens
    }

    pub fn has_physics(&self, bone_id: i32) -> bool {
        let bone = &self.bones.iter().find(|b| b.id == bone_id).unwrap();
        bone.phys_pos_damping > 0.
            || bone.phys_sway > 0.
            || bone.phys_scale_damping > 0.
            || bone.phys_rot_damping > 0.
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Default)]
pub struct TexAtlas {
    pub filename: String,
    #[serde(skip_deserializing)]
    pub size: Vec2I,
}


// used for the json
#[derive(serde::Serialize, serde::Deserialize, Clone, Default)]
#[serde(default)]
pub struct Root {
    pub version: String,
    pub baked_ik: bool,
    pub img_format: ExportImgFormat,
    #[serde(default, skip_serializing_if = "is_color_empty")]
    pub clear_color: Color,
    pub bones: Vec<Bone>,
    #[serde(default, skip_serializing_if = "are_anims_empty")]
    pub animations: Vec<Animation>,
    pub atlases: Vec<TexAtlas>,
    pub styles: Vec<Style>,
    pub visuals: Vec<Visuals>,
    pub physics: Vec<Physics>,
    /// audio files in the zip (`audio/…`), for animations' clips
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub audio: Vec<crate::audio::AudioFile>,
    /// cloned voices (their clips are among `audio`)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub voices: Vec<crate::dialog::ClonedVoice>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Default, PartialEq)]
#[serde(default)]
pub struct Style {
    pub id: i32,
    pub name: String,
    #[serde(skip)]
    pub active: bool,
    pub textures: Vec<Texture>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Default, PartialEq)]
pub struct Vec2I {
    pub x: i32,
    pub y: i32,
}

impl Vec2I {
    pub const fn new(x: i32, y: i32) -> Vec2I {
        Vec2I { x, y }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Default, PartialEq)]
#[serde(default)]
pub struct Texture {
    pub name: String,

    #[serde(skip)]
    pub offset: Vec2,
    #[serde(skip)]
    pub size: Vec2,

    /// size and offset should be saved as integers
    #[serde(default, rename = "offset")]
    pub ser_offset: Vec2I,
    #[serde(default, rename = "size")]
    pub ser_size: Vec2I,
    pub atlas_idx: i32,

    #[serde(skip)]
    pub data_id: i32,
}

#[derive(Clone, Default, PartialEq)]
pub struct TextureData {
    pub id: i32,
    pub image: image::DynamicImage,
    pub bind_group: Option<BindGroup>,
    pub ui_img: Option<egui::TextureHandle>,
}

#[derive(PartialEq, serde::Serialize, serde::Deserialize, Clone, Default)]
#[serde(default)]
pub struct Animation {
    pub name: String,
    pub id: i32,
    pub fps: i32,
    /// The animation's last frame, set in the timeline: playback loops here and
    /// exports stop here. 0 follows the last key.
    pub end_frame: i32,
    /// The active layer's keys (Base's, without layers): see `layers.rs`.
    pub keyframes: Vec<Keyframe>,
    /// Animation layers, bottom (Base) to top (docs/TIMELINE.md §5). Empty: just Base.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub layers: Vec<AnimLayer>,
    /// dialog audio placed on this animation's timeline (docs/LIP_SYNC.md §5)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub clips: Vec<crate::audio::AudioClip>,
    /// dialog lines and their takes (docs/LIP_SYNC.md §8)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub dialog: Vec<crate::dialog::DialogLine>,
    /// lip sync for the clips (docs/LIP_SYNC.md §7.1); keys in their generated layers
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub lipsync: Vec<crate::lipsync::LipSyncTrack>,
    /// The layer being edited: its keys are in `keyframes`. Saved files have 0.
    #[serde(skip_serializing_if = "is_zero_usize")]
    pub active_layer: usize,
    #[serde(skip)]
    pub elapsed: Option<Instant>,
}

fn is_zero_usize(v: &usize) -> bool {
    *v == 0
}

fn is_zero_i32(v: &i32) -> bool {
    *v == 0
}

/// A shape (morph target) on a mesh bone (docs/LIP_SYNC.md §4): offsets from the
/// rest positions, blended by weight before skinning. See `shapes.rs`.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Default, Debug)]
#[serde(default)]
pub struct MeshShape {
    /// unique on its bone, from 1
    pub id: i32,
    pub name: String,
    /// per vertex: by id in the editor, by index in saved files
    pub deltas: Vec<ShapeDelta>,
    /// the setup-pose weight (usually 0); animation keys it
    pub weight: f32,
    /// optional: "mouth", "brows"… for the UI and exclusive groups
    #[serde(skip_serializing_if = "String::is_empty")]
    pub group: String,
    /// the part of `deltas` that Generate Face made; the rest is the artist's
    /// corrections, kept when regenerating (docs/LIP_SYNC.md §6.7)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub generated: Vec<ShapeDelta>,
}

/// A face's landmark map (docs/LIP_SYNC.md §6.7): named points on the mesh.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Default, Debug)]
#[serde(default)]
pub struct FaceMap {
    pub view: FaceView,
    pub points: Vec<LandmarkPoint>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Default, Debug)]
#[serde(default)]
pub struct LandmarkPoint {
    pub name: String,
    /// vertex id in the editor, index in saved files
    pub vert: u32,
    /// suggested from the other side, not yet confirmed by the artist
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub derived: bool,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum FaceView {
    #[default]
    Front,
    ThreeQuarter,
    Profile,
}

/// A face-rig control (docs/LIP_SYNC.md §6.5): a helper bone whose offset from its
/// rest, and twist, drive shape weights. See `face.rs`.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Default, Debug)]
#[serde(default)]
pub struct FaceControl {
    /// its place in the layout: "Corner_L", "Jaw"…
    pub name: String,
    /// local position and rotation at rest (no shapes driven)
    pub rest: Vec2,
    pub rest_rot: f32,
    /// the travel for full weight
    pub range: f32,
    pub slots: Vec<ControlSlot>,
    /// the face mesh this rig was set up for: its shapes fill empty slots
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mesh: Option<i32>,
    /// FaceBot's limits; without them (rigs from before), `range` applies to all
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<ControlLimits>,
}

/// A direction a control can move, each driving its own shapes.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum ControlAxis {
    #[default]
    Up,
    Down,
    /// screen right (the character's left)
    Right,
    Left,
    /// counter-clockwise twist
    TwistCcw,
    TwistCw,
    /// toward the viewer (depth: lips out, jaw forward), carried in the bone's X scale
    Forward,
    Back,
    /// the control's Y scale above or below 1 (eyes: wide, and closed)
    ScaleUp,
    ScaleDown,
}

/// How far a control may go on each channel (docs/LIP_SYNC.md §6.5), from FaceBot's
/// limits: offsets from rest (x, y; mesh units), twist (radians), depth (in the bone's
/// X scale, above 1), and Y scale. Full weight is at the limit.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Default, Debug)]
#[serde(default)]
pub struct ControlLimits {
    pub x: (f32, f32),
    pub y: (f32, f32),
    pub twist: (f32, f32),
    pub depth: (f32, f32),
    pub scale: (f32, f32),
}

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Default, Debug)]
#[serde(default)]
pub struct ControlSlot {
    pub axis: ControlAxis,
    pub targets: Vec<SlotTarget>,
}

/// A shape a slot drives: on mesh bone `mesh`, shape `shape`, scaled by `weight`.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Default, Debug)]
#[serde(default)]
pub struct SlotTarget {
    pub mesh: i32,
    pub shape: i32,
    pub weight: f32,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Default, Debug)]
pub struct ShapeDelta {
    pub vert: u32,
    pub delta: Vec2,
}

#[derive(PartialEq, serde::Serialize, serde::Deserialize, Clone, Default, Debug)]
pub enum LayerMode {
    /// blends toward the layer's values by its weight
    #[default]
    Override,
    /// adds its offset from the setup pose (scale multiplies), by its weight
    Additive,
}

/// An animation layer (docs/TIMELINE.md §5.1).
#[derive(PartialEq, serde::Serialize, serde::Deserialize, Clone, Debug)]
#[serde(default)]
pub struct AnimLayer {
    pub id: i32,
    pub name: String,
    pub mode: LayerMode,
    /// 0..1
    pub weight: f32,
    pub muted: bool,
    pub solo: bool,
    /// no editing (e.g. a generated layer)
    pub locked: bool,
    /// owned by a lip-sync track, which regenerates its keys (docs/LIP_SYNC.md)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated: Option<i32>,
    /// Linear follows the animation's time; Looped repeats on its own (§5.7)
    pub play: PlayMode,
    /// plays this animation (its Base keys and generators) instead of its own keys
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<i32>,
    /// procedural channels, added to the layer's keys (§5.8)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub generators: Vec<Generator>,
    /// motion paths: at most one per bone (docs/MOTION_PATH.md)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub paths: Vec<crate::motion_path::MotionPath>,
    /// this layer's keys, while it isn't the active one
    pub keyframes: Vec<Keyframe>,
}

/// How a layer plays in time (docs/TIMELINE.md §5.7).
#[derive(PartialEq, serde::Serialize, serde::Deserialize, Clone, Debug, Default)]
pub enum PlayMode {
    /// frame for frame with the animation
    #[default]
    Linear,
    /// repeats every `length` seconds: its time is `(t × speed + phase) mod length`
    /// With `ping_pong` it plays forward then backward, so a cycle is twice as long.
    Looped {
        length: f32,
        speed: f32,
        phase: f32,
        free_running: bool,
        #[serde(default)]
        ping_pong: bool,
    },
}

/// A generator's shape.
#[derive(PartialEq, serde::Serialize, serde::Deserialize, Clone, Copy, Debug, Default)]
pub enum Wave {
    #[default]
    Sine,
    Triangle,
    Square,
    /// smooth value noise
    Noise,
}

/// A procedural channel (docs/TIMELINE.md §5.8): `offset + amplitude × wave(time)`,
/// added to what the layer's keys give.
#[derive(PartialEq, serde::Serialize, serde::Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Generator {
    pub bone_id: i32,
    pub element: AnimElement,
    pub wave: Wave,
    pub amplitude: f32,
    /// seconds per cycle (noise: per bump)
    pub period: f32,
    /// seconds
    pub phase: f32,
    pub offset: f32,
    /// noise only
    pub octaves: u32,
    pub seed: u32,
}

impl Default for Generator {
    fn default() -> Self {
        Generator {
            bone_id: -1,
            element: AnimElement::Rotation,
            wave: Wave::Sine,
            amplitude: 0.1,
            period: 3.,
            phase: 0.,
            offset: 0.,
            octaves: 2,
            seed: 1,
        }
    }
}

impl Default for AnimLayer {
    fn default() -> Self {
        AnimLayer {
            id: 0,
            name: String::new(),
            mode: LayerMode::Override,
            weight: 1.,
            muted: false,
            solo: false,
            locked: false,
            generated: None,
            play: PlayMode::Linear,
            link: None,
            generators: vec![],
            paths: vec![],
            keyframes: vec![],
        }
    }
}

impl Animation {
    /// The last frame: the End set in the timeline, or else the last key on any layer
    /// (0 without keys). Playback loops here, and exports stop here.
    pub fn last_frame(&self) -> i32 {
        if self.end_frame > 0 {
            return self.end_frame;
        }
        let layers = self.layers.iter().flat_map(|l| l.keyframes.iter());
        let keys = self.keyframes.iter().chain(layers).map(|kf| kf.frame).max().unwrap_or(0).max(0);
        // a motion path lasts as long as one pass of it (docs/MOTION_PATH.md), unless
        // its layer loops on its own
        let fps = self.fps.max(1) as f32;
        let paths = self.layers.iter().filter(|l| l.play == PlayMode::Linear).flat_map(|l| l.paths.iter());
        let paths = paths.map(|p| ((p.start + p.cycle().unwrap_or(p.lap())) * fps).round() as i32).max().unwrap_or(0);
        keys.max(paths)
    }

    /// Layer `i`'s keys, wherever they're kept (the active layer's are in `keyframes`).
    pub fn layer_keys(&self, i: usize) -> &[Keyframe] {
        if i == self.active_layer || self.layers.is_empty() {
            if i == self.active_layer {
                return &self.keyframes;
            }
            return &[];
        }
        self.layers.get(i).map_or(&[], |l| &l.keyframes)
    }

    /// Make layer `i` the one being edited: its keys move into `keyframes`.
    pub fn set_active_layer(&mut self, i: usize) {
        if i == self.active_layer || i >= self.layers.len() {
            return;
        }
        let active = self.active_layer;
        if let Some(layer) = self.layers.get_mut(active) {
            layer.keyframes = std::mem::take(&mut self.keyframes);
        }
        self.keyframes = std::mem::take(&mut self.layers[i].keyframes);
        self.active_layer = i;
    }

    /// A copy with Base's keys in `keyframes`, as files store it.
    pub fn normalized(&self) -> Animation {
        let mut anim = self.clone();
        anim.set_active_layer(0);
        anim
    }

    /// Add Base, if there are no layers yet, and a new layer on top. Returns its index.
    pub fn add_layer(&mut self, name: &str, mode: LayerMode) -> usize {
        if self.layers.is_empty() {
            self.layers.push(AnimLayer { id: 0, name: "Base".to_string(), ..Default::default() });
            self.active_layer = 0;
        }
        let id = self.layers.iter().map(|l| l.id).max().unwrap_or(0) + 1;
        self.layers.push(AnimLayer { id, name: name.to_string(), mode, ..Default::default() });
        self.layers.len() - 1
    }

    /// Return which frame has these attributes, or create a new one
    pub fn check_if_in_keyframe(
        &mut self,
        id: i32,
        frame: i32,
        element: AnimElement,
    ) -> (bool, usize) {
        macro_rules! is_same_frame {
            ($kf:expr) => {
                $kf.frame == frame && $kf.bone_id == id && $kf.element == element && $kf.shape == 0
            };
        }

        // check if this keyframe exists
        let mut exists_at = usize::MAX;
        for i in 0..self.keyframes.len() {
            let kf = &self.keyframes[i];
            if is_same_frame!(kf) {
                exists_at = i;
                break;
            }
        }

        if exists_at != usize::MAX {
            return (true, exists_at);
        }

        // create keyframe and return it
        self.keyframes.push(Keyframe {
            frame,
            bone_id: id,
            element: element.clone(),
            start_handle: utils::interp_preset(HandlePreset::Linear).0,
            end_handle: utils::interp_preset(HandlePreset::Linear).1,
            ..Default::default()
        });
        self.sort_keyframes();
        for i in 0..self.keyframes.len() {
            let kf = &self.keyframes[i];
            if is_same_frame!(kf) {
                return (false, i);
            }
        }

        (false, usize::MAX)
    }

    pub fn sort_keyframes(&mut self) {
        self.keyframes.sort_by(|a, b| a.frame.cmp(&b.frame));
    }

    pub fn remove_all_keyframes_of_frame(&mut self, frame: i32) {
        for k in (0..self.keyframes.len()).rev() {
            let kf = &self.keyframes[k];
            if kf.frame == frame {
                self.keyframes.remove(k);
            }
        }
    }

    /// Whether any layer has keys.
    pub fn has_keys(&self) -> bool {
        !self.keyframes.is_empty() || self.layers.iter().any(|l| !l.keyframes.is_empty())
    }

    pub fn get_frame(&self) -> i32 {
        if self.elapsed == None || !self.has_keys() {
            return 0;
        }

        let elapsed = self.elapsed.unwrap().elapsed().as_millis() as f32 / 1e3 as f32;
        let frametime = 1. / self.fps as f32;

        // Offset elapsed time with the selected frame.
        // This only applies for the first play cycle, since selected frame
        // is reset on the next one.
        // elapsed += shared.ui.anim.played_frame as f32 * frametime;

        (elapsed / frametime) as i32
    }

    pub fn set_frame(&mut self) -> i32 {
        if self.elapsed == None || !self.has_keys() {
            return 0;
        }

        let mut frame = self.get_frame();

        if frame >= self.last_frame() {
            self.elapsed = Some(Instant::now());
            frame = 0;
        }

        frame
    }
}

#[derive(PartialEq, serde::Serialize, serde::Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Keyframe {
    pub frame: i32,
    pub bone_id: i32,
    /// for `ShapeWeight` keys: the shape's id (`MeshShape::id`); 0 otherwise
    #[serde(skip_serializing_if = "is_zero_i32")]
    pub shape: i32,

    pub element: AnimElement,

    #[serde(default, skip_serializing_if = "is_str_empty")]
    pub value_str: String,
    #[serde(default, skip_serializing_if = "is_max")]
    pub value: f32,

    pub start_handle: Vec2,
    pub end_handle: Vec2,

    pub next_kf: i32,

    // unused in editor and official runtimes - just a helper for personal runtimes
    // to hardcode interpolations instead of implementing beziers
    pub handle_preset: HandlePreset,

    #[serde(skip)]
    pub label_top: f32,
}

#[derive(PartialEq, serde::Serialize, serde::Deserialize, Clone, Default, Debug, FromRepr)]
pub enum HandlePreset {
    #[default]
    Linear,
    SineIn,
    SineOut,
    SineInOut,
    Snap,
    Custom,
    // standard easings (easings.net), as cubic Béziers so they export exactly
    QuadIn,
    QuadOut,
    QuadInOut,
    CubicIn,
    CubicOut,
    CubicInOut,
    QuartIn,
    QuartOut,
    QuartInOut,
    QuintIn,
    QuintOut,
    QuintInOut,
    ExpoIn,
    ExpoOut,
    ExpoInOut,
    CircIn,
    CircOut,
    CircInOut,
    BackIn,
    BackOut,
    BackInOut,
}
enum_string!(HandlePreset);

impl HandlePreset {
    /// The presets offered in the keyframe panel, in menu order (`Custom` isn't picked).
    pub const MENU: [HandlePreset; 26] = [
        HandlePreset::Linear,
        HandlePreset::SineIn,
        HandlePreset::SineOut,
        HandlePreset::SineInOut,
        HandlePreset::QuadIn,
        HandlePreset::QuadOut,
        HandlePreset::QuadInOut,
        HandlePreset::CubicIn,
        HandlePreset::CubicOut,
        HandlePreset::CubicInOut,
        HandlePreset::QuartIn,
        HandlePreset::QuartOut,
        HandlePreset::QuartInOut,
        HandlePreset::QuintIn,
        HandlePreset::QuintOut,
        HandlePreset::QuintInOut,
        HandlePreset::ExpoIn,
        HandlePreset::ExpoOut,
        HandlePreset::ExpoInOut,
        HandlePreset::CircIn,
        HandlePreset::CircOut,
        HandlePreset::CircInOut,
        HandlePreset::BackIn,
        HandlePreset::BackOut,
        HandlePreset::BackInOut,
        HandlePreset::Snap,
    ];
}

// Despite the name, not all of these are animatable.
// Elements with NA are not animated.
#[derive(
    Eq, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize, Clone, Default, Debug, FromRepr
)]
#[rustfmt::skip]
pub enum AnimElement {
    #[default]
     /* 0 */ PositionX,
     /* 1 */ PositionY,
     /* 2 */ Rotation,
     /* 3 */ ScaleX,
     /* 4 */ ScaleY,
     /* 5 */ Zindex,
     /* 6 */ Texture,
     /* 7 */ IkBend,
     /* 8 */ Hidden,
     /* 9 */ IkWeight,
     /* A */ IkCopyRotation,
     /* B */ TintR,
     /* C */ TintG,
     /* D */ TintB,
     /* E */ TintA,
     /* F */ Locked,      // NA
     /* G */ GroupColorR, // NA
     /* H */ GroupColorG, // NA
     /* I */ GroupColorB, // NA
     /* J */ GroupColorA, // NA
     /* K */ PivotX, // NA
     /* L */ PivotY, // NA
     /* M */ PivotRot, // NA
     /* N */ PivotScaleX, // NA
     /* O */ PivotScaleY, // NA
     /* P */ Length, // NA
     /* Q */ ShapeWeight, // a shape's weight; Keyframe::shape says which
}

// iterable anim change icons IDs
#[rustfmt::skip]
pub const ANIM_ICON_ID: [usize; 21] = [
    /* 0 */ 0,
    /* 1 */ 1,
    /* 2 */ 2,
    /* 3 */ 3,
    /* 4 */ 4,
    /* 5 */ 5,
    /* 6 */ 6,
    /* 7 */ 5,
    /* 8 */ 7,
    /* 9 */ 7,
    /* A */ 5,
    /* B */ 8,
    /* C */ 9,
    /* D */ 10,
    /* E */ 6,
    /* K */ 5,
    /* F */ 10,
    /* G */ 10,
    /* H */ 10,
    /* I */ 10,
    /* J */ 10,
];

#[derive(Default, Clone, PartialEq, Debug)]
pub enum ActionType {
    #[default]
    Bone,
    Bones,
    Animation,
    Animations,
    Keyframe,
    Style,
    Styles,
    Texture,
    Textures,
    Cameras,
}
enum_string!(ActionType);

#[derive(Default, Clone, PartialEq)]
pub struct Action {
    pub action: ActionType,
    pub bones: Vec<Bone>,
    pub animations: Vec<Animation>,
    pub styles: Vec<Style>,
    pub cameras: Vec<crate::render_camera::RenderCamera>,
    pub continued: bool,
}
enum_string!(AnimElement);

#[derive(Default, Debug, Clone)]
pub struct BoneTops {
    pub tops: Vec<BoneTop>,
}

#[derive(Default, PartialEq, Clone, FromRepr)]
pub enum EditModes {
    #[default]
    Move,
    Rotate,
    Scale,
    Other,
}

/// A handle of the transform gizmo on the selected bone (`renderer::gizmo`). The one
/// pressed is the whole drag's: a drag never changes what it edits.
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum GizmoHandle {
    /// the bone's point: move freely
    Move,
    /// the arrows: move along one canvas axis
    MoveX,
    MoveY,
    /// the ring
    Rotate,
    /// the boxes: scale along one of the bone's own axes
    ScaleX,
    ScaleY,
}

impl GizmoHandle {
    pub fn mode(&self) -> EditModes {
        match self {
            GizmoHandle::Move | GizmoHandle::MoveX | GizmoHandle::MoveY => EditModes::Move,
            GizmoHandle::Rotate => EditModes::Rotate,
            GizmoHandle::ScaleX | GizmoHandle::ScaleY => EditModes::Scale,
        }
    }
}

/// The canvas toolbar's active tool (docs/TOPOLOGY_TOOLS.md §2.3). Move, Rotate and
/// Scale are all `Transform`; which one is `EditMode.current`.
#[derive(Default, PartialEq, Clone, Copy, Debug, FromRepr)]
pub enum Tool {
    #[default]
    Transform,
    Pan,
    Zoom,
    Pen,
    Eraser,
    /// Envelope radii and the weight view (docs/ENVELOPES.md §4.1, §4.4)
    Envelope,
    /// Weight painting on the selected mesh (docs/ENVELOPES.md §4.5)
    PaintWeights,
    /// Drawing and editing the selected bone's motion path (docs/MOTION_PATH.md §5)
    MotionPath,
}

impl Tool {
    /// Pen and Eraser edit the selected bone's mesh topology.
    pub fn edits_mesh(&self) -> bool {
        matches!(self, Tool::Pen | Tool::Eraser)
    }

    /// Pan and Zoom use the left button to move the camera.
    pub fn navigates(&self) -> bool {
        matches!(self, Tool::Pan | Tool::Zoom)
    }
}

#[derive(Default, PartialEq, Clone, FromRepr, serde::Serialize, serde::Deserialize, Debug)]
pub enum ExportImgFormat {
    #[default]
    PNG,
    JPG,
}
enum_string!(ExportImgFormat);

/// Bone transforms (id, pos, rot, scale) of the rest pose, kept while in Pose Mode.
pub type PoseSnapshot = Vec<(i32, Vec2, f32, Vec2)>;

#[derive(Default, Clone)]
pub struct EditMode {
    pub tool: Tool,
    /// Eraser mode: delete (leave a hole) instead of dissolve (keep the surface).
    pub eraser_delete: bool,
    /// Envelope tool: show every deforming bone's envelope, not just the selected ones
    pub show_all_envelopes: bool,
    /// draw render cameras on the canvas (docs/FRAME_SEQUENCES.md §4.2)
    pub show_cameras: bool,
    /// Paint Weights: brush mode, radius (screen px) and strength (0..1)
    pub paint_mode: crate::weights::PaintMode,
    /// Paint Weights: draw an outline instead of brushing; on release the mode applies
    /// to every vertex inside
    pub paint_lasso: bool,
    pub paint_radius: f32,
    pub paint_strength: f32,
    /// Pen: don't snap to vertices and edges (Shift held does the same).
    pub pen_no_snap: bool,
    /// Pen: keep segments at multiples of 45°.
    pub pen_angle_lock: bool,
    pub current: EditModes,
    pub temporary: Option<EditModes>,
    pub is_moving: bool,
    pub is_scaling: bool,
    pub is_rotating: bool,
    pub showing_mesh: bool,
    pub editing_mesh: bool,
    pub setting_bind_bone: bool,
    pub setting_ik_target: bool,
    pub anim_open: bool,
    pub time: f32,
    pub sel_time: f32,
    /// sculpting a shape (bone id, shape id): vertex drags edit its offsets, and it
    /// shows at full weight with the bone's other shapes at 0 (docs/LIP_SYNC.md §4.4)
    pub sculpt_shape: Option<(i32, i32)>,
    /// sculpting: unselected vertices this close (mesh units) to a dragged one follow
    /// it with a smooth falloff; 0 moves only the selection
    pub sculpt_radius: f32,
    /// show face rigs' masks and control tracks over the canvas
    pub show_face_rig: bool,
    pub export_bake_ik: bool,
    /// bake animation layers into Base (exports for runtimes)
    pub export_flatten_layers: bool,
    pub export_exclude_ik: bool,
    pub export_img_format: ExportImgFormat,
    pub export_clear_color: Color,
    pub export_tex_padding: Vec2,
    pub onion_layers: bool,
    pub holding_edit_mod: bool,
    pub holding_edit_snap: bool,
    pub editing_pivot: bool,
    /// Pose Mode: bones can be posed to test skinning; leaving it restores `pose_snapshot`
    pub pose_mode: bool,
    pub pose_snapshot: PoseSnapshot,
    /// undo stack length when Pose Mode was entered (pose edits are dropped on exit)
    pub pose_undo_len: usize,
}

#[derive(Default, PartialEq, Debug, Clone)]
pub struct BoneTop {
    pub id: i32,
    pub element: AnimElement,
    pub height: f32,
}
#[derive(Clone)]
pub struct RenderedFrame {
    pub buffer: wgpu::Buffer,
    pub width: u32,
    pub height: u32,
}

#[derive(Default)]
pub struct CopyBuffer {
    pub keyframes: Vec<Keyframe>,
    pub anims: Vec<Animation>,
    pub bones: Vec<Bone>,
}

#[derive(Default, Clone, PartialEq, Debug)]
pub enum Saving {
    #[default]
    None,
    CustomPath,
    Autosaving,
    Exporting,
    Spritesheet,
    Video,
    DragonBones,
    FrameSequence,
    Gltf,
}
enum_string!(Saving);

#[derive(serde::Serialize, serde::Deserialize, Default, Clone)]
#[serde(default)]
pub struct StartupResourceItem {
    pub code: String,
    pub url_type: StartupItemType,
    pub url: String,
    pub items: Vec<StartupResourceItem>,
    pub update_checker: bool,
    pub language: bool,
}

#[derive(serde::Serialize, serde::Deserialize, Default, PartialEq, Clone)]
pub enum StartupItemType {
    #[default]
    Custom,
    UserDocs,
}

#[derive(serde::Serialize, serde::Deserialize, Default, Clone)]
#[serde(default)]
pub struct Startup {
    pub resources: Vec<StartupResourceItem>,
}

#[derive(Default)]
pub struct UndoStates {
    pub undo_actions: Vec<Action>,
    pub redo_actions: Vec<Action>,
    pub unsaved_undo_actions: usize,
    pub prev_undo_actions: usize,
    pub temp_actions: Vec<Action>,
}

impl UndoStates {
    pub fn new_undo_bone(&mut self, bone: &Bone) {
        self.undo_actions.push(Action {
            action: ActionType::Bone,
            bones: vec![bone.clone()],
            ..Default::default()
        });
    }

    pub fn new_undo_anim(&mut self, anims: &Animation) {
        self.undo_actions.push(Action {
            action: ActionType::Animation,
            animations: vec![anims.clone()],
            ..Default::default()
        });
    }

    pub fn new_undo_style(&mut self, style: &Style) {
        self.undo_actions.push(Action {
            action: ActionType::Style,
            styles: vec![style.clone()],
            ..Default::default()
        });
    }

    pub fn new_undo_bones(&mut self, bones: &Vec<Bone>) {
        self.undo_actions.push(Action {
            action: ActionType::Bones,
            bones: bones.clone(),
            ..Default::default()
        });
    }

    pub fn new_undo_anims(&mut self, animations: &Vec<Animation>) {
        self.undo_actions.push(Action {
            action: ActionType::Animations,
            animations: animations.clone(),
            ..Default::default()
        });
    }

    pub fn new_undo_cameras(&mut self, cameras: &Vec<crate::render_camera::RenderCamera>) {
        self.undo_actions.push(Action {
            action: ActionType::Cameras,
            cameras: cameras.clone(),
            ..Default::default()
        });
    }

    pub fn new_undo_styles(&mut self, styles: &Vec<Style>) {
        self.undo_actions.push(Action {
            action: ActionType::Styles,
            styles: styles.clone(),
            ..Default::default()
        });
    }
}

#[derive(Default)]
pub struct RenderBuffer {
    pub vertex: Option<wgpu::Buffer>,
    pub index: Option<wgpu::Buffer>,
}

impl RenderBuffer {
    pub fn init(&mut self, device: &wgpu::Device, size: u64) {
        if self.vertex == None {
            self.vertex = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: size * std::mem::size_of::<GpuVertex>() as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        if self.index == None {
            self.index = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: size * (std::mem::size_of::<u32>() as u64 * 2),
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
    }
}

#[derive(Default)]
pub struct Renderer {
    pub editing_bone: bool,
    pub initialized_window: bool,
    pub has_loaded: bool,
    pub bone_init_rot: f32,
    pub bone_init_pivot_rot: f32,
    pub new_vert: Option<Vertex>,
    pub new_vert_site: crate::topology::VertSite,
    /// Zoom tool press: (anchor in screen px, zoom at press).
    pub zoom_drag: Option<(Vec2, f32)>,
    pub zoom_dragged: bool,
    /// Paint Weights: a stroke is in progress; where and when (egui time) its last dab
    /// was; the dab for the pending PaintWeights event (vertex id, falloff) and its mode.
    pub painting: bool,
    pub paint_last: Option<(Vec2, f32)>,
    pub paint_dab: Option<(Vec<(u32, f32)>, crate::weights::PaintMode)>,
    /// Paint Weights lasso: the outline being drawn (screen px), and the vertices it
    /// closed around for the pending PaintLasso event, with the mode.
    pub lasso: Vec<Vec2>,
    pub lasso_hit: Option<(Vec<u32>, crate::weights::PaintMode)>,
    pub paint_buffer: RenderBuffer,
    /// Eraser: a stroke is in progress (left button held since a press on the canvas).
    pub erasing: bool,
    /// Eraser: cursor position (screen px) of the stroke's last erase.
    pub erase_last: Option<Vec2>,
    /// Eraser: the hit for the pending EraseMesh event, and whether it deletes.
    pub erase_pick: Option<(crate::mesh_tools::Pick, bool)>,
    /// Pen: the cuts placed so far, applied together on Enter.
    pub pen_cuts: Vec<crate::pen::PenCut>,
    /// Pen: the last cut is still being drawn (the next click extends it).
    pub pen_open: bool,
    /// Pen: bumped whenever `pen_cuts` changes, to refresh the preview.
    pub pen_rev: u64,
    /// Pen: the preview's key (rev, bone id, vertex and index counts), the
    /// resulting mesh, and its report.
    pub pen_preview: Option<((u64, i32, usize, usize), Bone, crate::pen::CutReport)>,
    pub started_dragging_verts: bool,
    pub temp_bones: Vec<Bone>,
    pub render_points: bool,
    pub render_kites: bool,
    pub render_textures: bool,
    pub render_mesh_wf: bool,
    pub render_rects: bool,
    pub on_point: bool,
    /// the selected bone's tail handle is under the cursor / being dragged
    pub tail_hovered: bool,
    pub dragging_tail: bool,
    /// the transform gizmo's handle under the cursor, and the one being dragged
    pub gizmo_hover: Option<GizmoHandle>,
    pub gizmo_drag: Option<GizmoHandle>,
    pub clicked_vert_id: i32,
    pub is_hovering_bone: bool,
    pub mobile: bool,

    // bindgroups
    pub generic_bindgroup: Option<BindGroup>,
    pub circle_bindgroup: Option<BindGroup>,
    pub ring_bindgroup: Option<BindGroup>,
    pub selected_ring_bindgroup: Option<BindGroup>,
    pub flow_kite_bindgroup: Option<BindGroup>,
    /// Repeating edge patterns (MESH_DISPLAY.md §2.2): dotted, dashed
    pub edge_pattern_bindgroups: Option<[BindGroup; 2]>,

    // buffers
    pub meshframe_buffer: RenderBuffer,
    /// Patterned edges of the mesh being edited, drawn before `meshframe_buffer`
    pub edge_buffer: RenderBuffer,
    /// Mesh wireframe view: its own buffers, so it doesn't overwrite the edit
    /// overlay's within the same frame
    pub wireframe_buffer: RenderBuffer,
    pub wireframe_edge_buffer: RenderBuffer,
    /// Envelope tool: capsule fills, handles and weight points / dashed outlines
    pub envelope_buffer: RenderBuffer,
    pub envelope_edge_buffer: RenderBuffer,
    /// Envelope tool: the radius handle under the cursor / being dragged
    pub envelope_hovered: Option<EnvelopeField>,
    pub envelope_drag: Option<EnvelopeField>,
    /// IK target gizmos (circle and cross) / dotted links to their parents
    pub ik_gizmo_buffer: RenderBuffer,
    pub ik_link_buffer: RenderBuffer,
    /// Envelope tool: the selected mesh's binds, labelled on their bones' envelopes
    pub envelope_labels: Vec<EnvelopeLabel>,
    pub bone_buffer: RenderBuffer,
    pub prev_onion_buffer: RenderBuffer,
    pub next_onion_buffer: RenderBuffer,
    pub point_buffer: RenderBuffer,
    pub kite_buffer: RenderBuffer,
    pub attachment_line_buffer: RenderBuffer,
    pub sel_bone_buffer: RenderBuffer,
    pub gridline_buffer: RenderBuffer,
    pub ring_buffer: RenderBuffer,
    pub selected_ring_buffer: RenderBuffer,
    pub rect_buffer: RenderBuffer,
}

#[derive(Default, PartialEq, Clone, Debug)]
pub enum Events {
    #[default]
    None,
    Undo,
    Redo,

    CamZoomIn,
    CamZoomOut,
    CamZoomScroll,

    EditModeMove,
    EditModeRotate,
    EditModeScale,

    SelectBone,
    SelectAnimFrame,
    SelectAnim,
    SelectStyle,

    DeleteBone,
    DeleteAnim,
    DeleteSelectedTextures,
    DeleteStyle,
    DeleteVertex,
    DeleteTriangle,
    RetriangulateVerts,
    SetTool,
    FitView,
    EraseStart,
    EraseMesh,
    SetEraserDelete,
    PenApply,
    PenCancel,
    PenBackspace,
    TogglePenAngleLock,
    TogglePenSnap,
    DeleteKeyframesByFrame,
    DeleteKeyframeLine,

    CopyBone,
    PasteBone,
    CopySelectedKeyframes,
    PasteKeyframesOnFrame,

    NewAnimation,
    NewStyle,
    NewBone,
    ExtrudeBone,
    NewArmature,
    NewVertex,

    RenameAnim,
    RenameStyle,
    RenameTex,
    RenameBone,

    SetBoneTexture,

    DragBone,
    DragVertex,
    MigrateTexture,
    MoveTexture,
    MoveStyle,
    MoveAnimation,

    ToggleAnimPlaying,
    ToggleStyleActive,
    ToggleShowingMesh,
    ToggleEditingMesh,
    ToggleSettingIkTarget,
    ToggleSettingBindBone,
    ToggleAnimPanelOpen,
    ToggleIkFolded,
    TogglePhysFolded,
    ToggleIkEnabled,
    BindToSkeleton,
    PaintWeights,
    PaintLasso,
    TogglePaintLasso,
    SetPaintMode,
    SetPaintRadius,
    SetPaintStrength,
    ClearAllBinds,
    ToggleEnvelopeWeights,
    SetMaxInfluences,
    AddBonesInReach,
    UnlockSelectedVerts,
    UnlockAllVerts,
    SelectOutsideVerts,
    EditEnvelope,
    ToggleEnvelopeOpen,
    ToggleShowAllEnvelopes,
    ToggleShowCameras,
    AddCamera,
    SelectCamera,
    SetCamera,
    DeleteCamera,
    DuplicateCamera,
    FitCamera,
    SetIkTargetSpace,
    InsertKeyframe,
    InsertKeyframeAll,
    Breakdown,
    DeleteBoneKeyframes,
    AddIk,
    RemoveIk,
    SetIkChain,
    ToggleMeshdefFolded,
    ToggleEffectsFolded,
    ToggleBindPathing,
    ToggleBakingIk,
    ToggleExcludeIk,

    OpenModal,
    UnselectAll,
    OpenPolarModal,
    PointerOnUi,

    DuplicateAnim,
    ToggleBoneFolded,
    ToggleBoneAnimFolded,
    EditBone,
    UpdateCurrentEditing,
    SaveEditedBone,
    SaveBone,
    SaveAnimation,
    ApplySettings,
    ResetConfig,
    EditCamera,
    ClickVertex,
    CancelPendingTexture,
    AdjustKeyframesByFPS,
    SetAnimEnd,
    DeleteKeyframeGroup,
    ScaleSelectedKeyframes,
    AddLayer,
    SelectLayer,
    SetLayer,
    DeleteLayer,
    DuplicateLayer,
    MergeLayerDown,
    FlattenLayers,
    CloseLoop,
    LoopKeys,
    SetPath,
    PathFromKeys,
    DeletePath,
    BakePath,
    BakeGenerator,
    MoveLayer,
    EditShapeWeight,
    AddShape,
    DeleteShape,
    SetShape,
    ToggleSculptShape,
    DuplicateShape,
    CaptureShape,
    SetUpFace,
    AddStandardShapes,
    SetFaceControl,
    FaceLandmarks,
    OpenFacePanel,
    SetClip,
    DeleteClip,
    GenerateLipSync,
    SetDialogLine,
    DeleteDialogLine,
    AddTake,
    UseTake,
    DeleteTake,
    AddClonedVoice,
    DeleteClonedVoice,
    DeleteLipSync,
    BakeLipSync,
    SetMouthRig,
    SetSculptRadius,
    ResetVertices,
    SelectBind,
    DeleteIkTarget,
    CenterBoneVerts,
    TraceBoneVerts,
    SetBindWeight,
    SetVertShare,
    SetBindPose,
    SetBindPoseAll,
    TogglePoseMode,
    ClearBindPose,
    OpenFileErrModal,
    SetExportClearColor,
    SetExportImgFormat,
    SetExportTexPadding,
    OpenExportModal,
    UpdateConfig,
    UpdateKeyframeTransition,
    ToggleOnionLayers,
    UpdateRenderOptions,
    SetTemporaryEditMode,
    ToggleEditModifying,
    ToggleEditSnapping,
    ToggleEditAlt,
    RaiseGlobalZindex,

    TogglePhysField,
    SetRotResistance,
    SetPosDamping,
    SetScaleDamping,
    SetRotDamping,
    SetRotBounce,
    SetPosRatio,
    SetScaleRatio,
    SelectVertex,

    EditVertexPos,
    EditVertexUV,
    SetHoveringVertId,
    SetHoveringBoneId,
    SetHoveringTri,
    SetHoveringLine,
    CreateEmptyTexture,
    ImportPsdArmature,
    CreateParentBone,
    DeleteSelectedKeyframes,
    MoveSelectedKeyframes,
    GlobalCopy,
    GlobalPaste,
    TrimTexture,
    ToggleSelectedTexture,
    ToggleEditingPivot,
}

enum_string!(Events);

#[derive(Default)]
pub struct EventState {
    pub events: Vec<Events>,
    pub values: Vec<f32>,
    pub str_values: Vec<String>,
}

macro_rules! generic_event {
    ($name:ident, $enum:expr) => {
        pub fn $name(&mut self) {
            self.events.push($enum);
            self.values.push(-1.);
            self.str_values.push("".to_string());
        }
    };
}

macro_rules! event_with_value {
    ($name:ident, $enum:expr, $id_name:ident, $id_type:ident) => {
        pub fn $name(&mut self, $id_name: $id_type) {
            self.events.push($enum);
            self.values.push($id_name as f32);
            self.str_values.push("".to_string());
        }
    };
}

type E = Events;

impl EventState {
    generic_event!(new_animation, Events::NewAnimation);
    generic_event!(apply_settings, Events::ApplySettings);
    generic_event!(reset_config, Events::ResetConfig);
    generic_event!(new_bone, Events::NewBone);
    generic_event!(extrude_bone, Events::ExtrudeBone);
    generic_event!(new_style, Events::NewStyle);
    generic_event!(unselect_all, Events::UnselectAll);
    generic_event!(cam_zoom_scroll, Events::CamZoomScroll);
    generic_event!(undo, Events::Undo);
    generic_event!(redo, Events::Redo);
    generic_event!(cam_zoom_in, Events::CamZoomIn);
    generic_event!(cam_zoom_out, Events::CamZoomOut);
    generic_event!(edit_mode_move, Events::EditModeMove);
    generic_event!(edit_mode_rotate, Events::EditModeRotate);
    generic_event!(edit_mode_scale, Events::EditModeScale);
    generic_event!(new_armature, Events::NewArmature);
    generic_event!(new_vertex, Events::NewVertex);
    generic_event!(retriangulate_verts, Events::RetriangulateVerts);
    event_with_value!(set_tool, E::SetTool, tool, usize);
    generic_event!(fit_view, Events::FitView);
    generic_event!(erase_start, Events::EraseStart);
    generic_event!(erase_mesh, Events::EraseMesh);
    event_with_value!(set_eraser_delete, E::SetEraserDelete, delete, usize);
    generic_event!(pen_apply, Events::PenApply);
    generic_event!(pen_cancel, Events::PenCancel);
    generic_event!(pen_backspace, Events::PenBackspace);
    generic_event!(toggle_pen_angle_lock, Events::TogglePenAngleLock);
    generic_event!(toggle_pen_snap, Events::TogglePenSnap);
    generic_event!(cancel_pending_texture, Events::CancelPendingTexture);
    generic_event!(reset_vertices, Events::ResetVertices);
    generic_event!(set_bind_pose, Events::SetBindPose);
    generic_event!(set_bind_pose_all, Events::SetBindPoseAll);
    generic_event!(toggle_pose_mode, Events::TogglePoseMode);
    generic_event!(clear_bind_pose, Events::ClearBindPose);
    generic_event!(delete_ik_target, Events::DeleteIkTarget);
    generic_event!(center_bone_verts, Events::CenterBoneVerts);
    generic_event!(trace_bone_verts, Events::TraceBoneVerts);
    generic_event!(open_export_modal, Events::OpenExportModal);
    generic_event!(update_config, Events::UpdateConfig);
    generic_event!(save_animation, Events::SaveAnimation);
    generic_event!(update_render_options, Events::UpdateRenderOptions);
    generic_event!(create_empty_texture, Events::CreateEmptyTexture);
    generic_event!(import_psd_armature, Events::ImportPsdArmature);
    generic_event!(delete_selected_keyframes, Events::DeleteSelectedKeyframes);
    generic_event!(global_copy, Events::GlobalCopy);
    generic_event!(global_paste, Events::GlobalPaste);
    generic_event!(copy_selected_keyframes, Events::CopySelectedKeyframes);
    generic_event!(delete_sel_texes, Events::DeleteSelectedTextures);
    generic_event!(toggle_editing_pivot, Events::ToggleEditingPivot);
    generic_event!(toggle_editing_mesh, Events::ToggleEditingMesh);
    event_with_value!(select_anim, Events::SelectAnim, anim_id, usize);
    event_with_value!(select_style, Events::SelectStyle, style_id, i32);
    event_with_value!(delete_bone, Events::DeleteBone, bone_id, usize);
    event_with_value!(delete_anim, Events::DeleteAnim, anim_id, usize);
    event_with_value!(delete_style, Events::DeleteStyle, style_id, usize);
    event_with_value!(duplicate_anim, Events::DuplicateAnim, anim_id, usize);
    event_with_value!(copy_bone, Events::CopyBone, bone_id, usize);
    event_with_value!(paste_bone, Events::PasteBone, bone_id, usize);
    event_with_value!(delete_vertex, Events::DeleteVertex, vert_idx, usize);
    event_with_value!(drag_vertex, Events::DragVertex, vert_id, usize);
    event_with_value!(click_vertex, Events::ClickVertex, vert_id, usize);
    event_with_value!(delete_triangle, Events::DeleteTriangle, idx, usize);
    event_with_value!(adjust_keyframes_by_fps, E::AdjustKeyframesByFPS, fps, usize);
    event_with_value!(set_anim_end, E::SetAnimEnd, end_frame, i32);

    /// Add a layer to the selected animation (on top), and make it the active one.
    pub fn add_layer(&mut self, mode: LayerMode) {
        self.events.push(E::AddLayer);
        self.values.push(if mode == LayerMode::Additive { 1. } else { 0. });
        self.str_values.push("".to_string());
    }

    fn layer_event(&mut self, event: Events, index: usize) {
        self.events.push(event);
        self.values.push(index as f32);
        self.str_values.push("".to_string());
    }

    pub fn select_layer(&mut self, index: usize) {
        self.layer_event(E::SelectLayer, index);
    }
    pub fn delete_layer(&mut self, index: usize) {
        self.layer_event(E::DeleteLayer, index);
    }
    pub fn duplicate_layer(&mut self, index: usize) {
        self.layer_event(E::DuplicateLayer, index);
    }
    pub fn merge_layer_down(&mut self, index: usize) {
        self.layer_event(E::MergeLayerDown, index);
    }
    pub fn flatten_layers(&mut self) {
        self.layer_event(E::FlattenLayers, 0);
    }
    /// Set a shape's weight: keyed at `frame` of `anim`, or the setup weight
    /// (`anim` usize::MAX or `frame` -1).
    pub fn edit_shape_weight(&mut self, bone_id: i32, shape: i32, value: f32, anim: usize, frame: i32, new_step: bool) {
        self.events.push(E::EditShapeWeight);
        self.values.push(bone_id as f32);
        self.values.push(shape as f32);
        self.values.push(value);
        self.values.push(if anim == usize::MAX { -1. } else { anim as f32 });
        self.values.push(frame as f32);
        self.values.push(if new_step { 1. } else { 0. });
    }

    /// Start sculpting a shape (vertex drags edit its offsets), or stop.
    pub fn toggle_sculpt_shape(&mut self, bone_id: i32, shape: i32) {
        self.events.push(E::ToggleSculptShape);
        self.values.push(bone_id as f32);
        self.str_values.push(shape.to_string());
    }

    /// Landmark map edits (docs/LIP_SYNC.md §6.7), as `op|args`: `map|name|vert`,
    /// `clear|name`, `clear_all`, `view|Front`, `derive`, `generate|visemes|strength`.
    pub fn face_landmarks(&mut self, mesh_id: i32, op: &str) {
        self.events.push(E::FaceLandmarks);
        self.values.push(mesh_id as f32);
        self.str_values.push(op.to_string());
    }

    /// Open the Face Rig panel.
    /// Add or change an audio clip on the selected animation (matched by id).
    /// `new_step` makes an undo step, so dragging a clip is one.
    pub fn set_clip(&mut self, clip: &crate::audio::AudioClip, new_step: bool) {
        self.events.push(E::SetClip);
        self.values.push(if new_step { 1. } else { 0. });
        self.str_values.push(serde_json::to_string(clip).unwrap());
    }

    /// Remove an audio clip from the selected animation.
    pub fn delete_clip(&mut self, id: i32) {
        self.events.push(E::DeleteClip);
        self.values.push(id as f32);
        self.str_values.push(String::new());
    }

    /// Save a lip-sync track (added if new) and make its keys.
    pub fn generate_lipsync(&mut self, track: &crate::lipsync::LipSyncTrack) {
        self.events.push(E::GenerateLipSync);
        self.values.push(track.id as f32);
        self.str_values.push(serde_json::to_string(track).unwrap());
    }

    /// Remove a lip-sync track and its layer.
    pub fn delete_lipsync(&mut self, id: i32) {
        self.events.push(E::DeleteLipSync);
        self.values.push(id as f32);
        self.str_values.push(String::new());
    }

    /// Turn a lip-sync track's layer into an ordinary one.
    pub fn bake_lipsync(&mut self, id: i32) {
        self.events.push(E::BakeLipSync);
        self.values.push(id as f32);
        self.str_values.push(String::new());
    }

    /// Add or change a dialog line (matched by id). `new_step` makes an undo step, so
    /// typing a line is one.
    pub fn set_dialog_line(&mut self, line: &crate::dialog::DialogLine, new_step: bool) {
        self.events.push(E::SetDialogLine);
        self.values.push(if new_step { 1. } else { 0. });
        self.str_values.push(serde_json::to_string(line).unwrap());
    }

    /// Remove a dialog line, with its clip and lip sync.
    pub fn delete_dialog_line(&mut self, id: i32) {
        self.events.push(E::DeleteDialogLine);
        self.values.push(id as f32);
        self.str_values.push(String::new());
    }

    /// Add a generated take to a line and use it. Its audio is waiting in
    /// `Ui::pending_audio`.
    pub fn add_take(&mut self, line: i32, take: &crate::dialog::Take) {
        self.events.push(E::AddTake);
        self.values.push(line as f32);
        self.str_values.push(serde_json::to_string(&(line, take)).unwrap());
    }

    /// Use one of a line's takes (it becomes the line's clip, lip-synced).
    pub fn use_take(&mut self, line: i32, take: i32) {
        self.events.push(E::UseTake);
        self.values.push(line as f32);
        self.str_values.push(format!("{line}|{take}"));
    }

    /// Add a cloned voice to the rig; its clip waits in `Ui::pending_audio`.
    pub fn add_cloned_voice(&mut self, voice: &crate::dialog::ClonedVoice) {
        self.events.push(E::AddClonedVoice);
        self.values.push(voice.id as f32);
        self.str_values.push(serde_json::to_string(voice).unwrap());
    }

    pub fn delete_cloned_voice(&mut self, id: i32) {
        self.events.push(E::DeleteClonedVoice);
        self.values.push(id as f32);
        self.str_values.push(String::new());
    }

    pub fn delete_take(&mut self, line: i32, take: i32) {
        self.events.push(E::DeleteTake);
        self.values.push(line as f32);
        self.str_values.push(format!("{line}|{take}"));
    }

    /// Set (or with `None`, clear back to automatic) the mouth rig a bone hosts.
    pub fn set_mouth_rig(&mut self, bone_id: i32, rig: Option<&crate::lipsync::MouthRig>) {
        self.events.push(E::SetMouthRig);
        self.values.push(bone_id as f32);
        self.str_values.push(serde_json::to_string(&rig).unwrap());
    }

    pub fn open_face_panel(&mut self) {
        self.events.push(E::OpenFacePanel);
        self.values.push(0.);
        self.str_values.push(String::new());
    }

    /// Add a face rig for a mesh (docs/LIP_SYNC.md §6.5).
    pub fn set_up_face(&mut self, mesh_id: i32, root_name: &str) {
        self.events.push(E::SetUpFace);
        self.values.push(mesh_id as f32);
        self.str_values.push(root_name.to_string());
    }

    /// Add the standard face shapes a mesh lacks (with the visemes when `visemes`).
    pub fn add_standard_shapes(&mut self, mesh_id: i32, visemes: bool) {
        self.events.push(E::AddStandardShapes);
        self.values.push(mesh_id as f32);
        self.str_values.push(if visemes { "1" } else { "0" }.to_string());
    }

    /// Replace a face control's settings (rest, range, slots).
    pub fn set_face_control(&mut self, bone_id: i32, control: &FaceControl) {
        self.events.push(E::SetFaceControl);
        self.values.push(bone_id as f32);
        self.str_values.push(serde_json::to_string(control).unwrap());
    }

    /// Capture the mesh as it's posed now as a new shape (docs/LIP_SYNC.md §4.4).
    pub fn capture_shape(&mut self, bone_id: i32, name: &str) {
        self.events.push(E::CaptureShape);
        self.values.push(bone_id as f32);
        self.str_values.push(name.to_string());
    }

    /// Sculpting's soft radius (0: only the selection moves).
    pub fn set_sculpt_radius(&mut self, radius: f32) {
        self.events.push(E::SetSculptRadius);
        self.values.push(radius);
        self.str_values.push(String::new());
    }

    /// Copy a shape (mirrored across the mesh's x axis when `mirror`), as a new one.
    pub fn duplicate_shape(&mut self, bone_id: i32, shape: i32, mirror: bool) {
        self.events.push(E::DuplicateShape);
        self.values.push(bone_id as f32);
        self.str_values.push(format!("{shape}|{}", if mirror { 1 } else { 0 }));
    }

    /// Add an empty shape to a mesh bone.
    pub fn add_shape(&mut self, bone_id: i32, name: &str) {
        self.events.push(E::AddShape);
        self.values.push(bone_id as f32);
        self.str_values.push(name.to_string());
    }

    /// Delete a shape, and its keys.
    pub fn delete_shape(&mut self, bone_id: i32, shape: i32) {
        self.events.push(E::DeleteShape);
        self.values.push(bone_id as f32);
        self.str_values.push(shape.to_string());
    }

    /// Replace a shape (name, offsets, group, setup weight). `new_step` makes an
    /// undo step, so a sculpt stroke is one.
    pub fn set_shape(&mut self, bone_id: i32, shape: &MeshShape, new_step: bool) {
        self.events.push(E::SetShape);
        self.values.push(bone_id as f32);
        self.str_values.push(format!("{}|{}", if new_step { 1 } else { 0 }, serde_json::to_string(shape).unwrap()));
    }

    /// Move layer `index` up (`by` 1) or down (-1) the stack.
    pub fn move_layer(&mut self, index: usize, by: i32) {
        self.events.push(E::MoveLayer);
        self.values.push(index as f32);
        self.str_values.push(by.to_string());
    }
    pub fn close_loop(&mut self, index: usize) {
        self.layer_event(E::CloseLoop, index);
    }
    /// Move `keys` (of the active layer) to a new Looped layer that repeats them.
    pub fn loop_keys(&mut self, keys: &[Keyframe], ping_pong: bool) {
        self.events.push(E::LoopKeys);
        self.values.push(if ping_pong { 1. } else { 0. });
        self.str_values.push(serde_json::to_string(keys).unwrap());
    }
    /// Give `path`'s bone this motion path, replacing the one it has. A new one goes on
    /// the active layer (or on a new layer, when Base is active). `new_step` makes an undo step, so
    /// dragging a node is one.
    pub fn set_path(&mut self, path: &crate::motion_path::MotionPath, new_step: bool) {
        self.events.push(E::SetPath);
        self.values.push(if new_step { 1. } else { 0. });
        self.str_values.push(serde_json::to_string(path).unwrap());
    }
    /// Turn a bone's position keys on the active layer into a motion path.
    pub fn path_from_keys(&mut self, bone_id: i32) {
        self.events.push(E::PathFromKeys);
        self.values.push(bone_id as f32);
        self.str_values.push("".to_string());
    }
    /// Remove a bone's motion path.
    pub fn delete_path(&mut self, bone_id: i32) {
        self.events.push(E::DeletePath);
        self.values.push(bone_id as f32);
        self.str_values.push("".to_string());
    }
    /// Turn a bone's motion path into keys, on its layer.
    pub fn bake_path(&mut self, bone_id: i32) {
        self.events.push(E::BakePath);
        self.values.push(bone_id as f32);
        self.str_values.push("".to_string());
    }
    /// Bake generator `generator` of layer `index` into keys.
    pub fn bake_generator(&mut self, index: usize, generator: usize) {
        self.events.push(E::BakeGenerator);
        self.values.push(index as f32);
        self.str_values.push(generator.to_string());
    }

    /// Set layer `index`'s settings (not its keys). `new_step` makes an undo step, so
    /// dragging the weight is one.
    pub fn set_layer(&mut self, index: usize, layer: &AnimLayer, new_step: bool) {
        let settings = AnimLayer { keyframes: vec![], ..layer.clone() };
        self.events.push(E::SetLayer);
        self.values.push(if new_step { 1. } else { 0. });
        self.str_values.push(serde_json::to_string(&(index, settings)).unwrap());
    }

    /// Scale the selected keys in time by `factor` around `pivot` (a frame).
    pub fn scale_selected_keyframes(&mut self, pivot: i32, factor: f32) {
        self.events.push(E::ScaleSelectedKeyframes);
        self.values.push(pivot as f32);
        self.values.push(factor);
    }

    /// Delete a bone's keys of one property group (a timeline row).
    pub fn delete_keyframe_group(&mut self, bone_id: i32, group: crate::timeline_rows::Group) {
        self.events.push(E::DeleteKeyframeGroup);
        self.values.push(bone_id as f32);
        self.values.push(group as usize as f32);
    }
    event_with_value!(toggle_showing_mesh, E::ToggleShowingMesh, visible, usize);
    event_with_value!(select_bind, Events::SelectBind, idx, i32);
    event_with_value!(toggle_setting_ik_target, E::ToggleSettingIkTarget, idx, i32);
    event_with_value!(toggle_setting_bind_bone, E::ToggleSettingBindBone, idx, i32);
    event_with_value!(toggle_ik_folded, Events::ToggleIkFolded, toggle, usize);
    event_with_value!(toggle_phys_folded, Events::TogglePhysFolded, toggle, usize);
    event_with_value!(toggle_meshdef_folded, E::ToggleMeshdefFolded, toggle, usize);
    event_with_value!(toggle_effects_folded, E::ToggleEffectsFolded, toggle, usize);
    event_with_value!(save_edited_bone, Events::SaveEditedBone, bone_idx, usize);
    event_with_value!(save_bone, Events::SaveBone, bone_idx, usize);
    event_with_value!(toggle_baking_ik, Events::ToggleBakingIk, toggle, usize);
    event_with_value!(toggle_exclude_ik, Events::ToggleExcludeIk, toggle, usize);
    event_with_value!(set_export_img_format, E::SetExportImgFormat, idx, usize);
    event_with_value!(toggle_onion_layers, E::ToggleOnionLayers, toggle, usize);
    #[rustfmt::skip]    event_with_value!(paste_keyframes_on_frame, Events::PasteKeyframesOnFrame, frame, i32);
    #[rustfmt::skip]    event_with_value!(toggle_anim_panel_open, E::ToggleAnimPanelOpen, toggle, usize);
    #[rustfmt::skip]    event_with_value!(delete_keyframes_by_frame, E::DeleteKeyframesByFrame, frame, i32);
    event_with_value!(set_temporary_edit_mode, E::SetTemporaryEditMode, mode, u32);
    event_with_value!(toggle_edit_modifying, E::ToggleEditModifying, mode, u32);
    event_with_value!(toggle_edit_snapping, E::ToggleEditSnapping, mode, u32);
    event_with_value!(update_current_editing, E::UpdateCurrentEditing, mode, u32);
    event_with_value!(raise_global_zindex, E::RaiseGlobalZindex, bone_id, i32);
    event_with_value!(toggle_phys_field, E::TogglePhysField, field, i32); // 0 - pos, 1 - rot, 2 - scale
    event_with_value!(set_rot_resistance, E::SetRotResistance, res, f32);
    event_with_value!(set_pos_damping, E::SetPosDamping, damp, f32);
    event_with_value!(set_scale_damping, E::SetScaleDamping, damp, f32);
    event_with_value!(set_rot_damping, E::SetRotDamping, damp, f32);
    event_with_value!(set_rot_bounce, E::SetRotBounce, bounce, f32);
    event_with_value!(set_hovering_vert_id, E::SetHoveringVertId, vert_id, i32);
    event_with_value!(set_hovering_bone_id, E::SetHoveringBoneId, bone_id, i32);
    event_with_value!(set_hovering_tri, E::SetHoveringTri, value, i32);
    event_with_value!(set_hovering_line, E::SetHoveringLine, value, i32);
    event_with_value!(set_pos_ratio, E::SetPosRatio, value, f32);
    event_with_value!(set_scale_ratio, E::SetScaleRatio, value, f32);
    #[rustfmt::skip]    event_with_value!(create_parent_bone, Events::CreateParentBone, of_bone_id, i32);
    #[rustfmt::skip]    event_with_value!(move_selected_keyframes, Events::MoveSelectedKeyframes, dropped_frame, i32);
    #[rustfmt::skip]    event_with_value!(toggle_edit_alt, Events::ToggleEditAlt, toggle, i32);
    generic_event!(add_ik, Events::AddIk);
    generic_event!(toggle_show_all_envelopes, Events::ToggleShowAllEnvelopes);
    generic_event!(toggle_show_cameras, Events::ToggleShowCameras);
    generic_event!(add_camera, Events::AddCamera);
    event_with_value!(select_camera, Events::SelectCamera, id, i32);
    event_with_value!(delete_camera, Events::DeleteCamera, id, i32);
    event_with_value!(duplicate_camera, Events::DuplicateCamera, id, i32);

    /// Replace the camera with `camera.id`. `new_step`: start an undo step (a drag
    /// pushes one at its start, then edits in place).
    pub fn set_camera(&mut self, camera: &crate::render_camera::RenderCamera, new_step: bool) {
        self.events.push(Events::SetCamera);
        self.values.push(if new_step { 1. } else { 0. });
        self.str_values.push(serde_json::to_string(camera).unwrap());
    }

    /// Fit the camera `id` to the rest pose (`to_anims` false) or every animation.
    pub fn fit_camera(&mut self, id: i32, to_anims: bool) {
        self.events.push(Events::FitCamera);
        self.values.push(id as f32);
        self.str_values.push(if to_anims { "anims" } else { "rest" }.to_string());
    }
    generic_event!(insert_keyframe, Events::InsertKeyframe);
    generic_event!(insert_keyframe_all, Events::InsertKeyframeAll);
    event_with_value!(breakdown, Events::Breakdown, amount, f32);
    generic_event!(delete_bone_keyframes, Events::DeleteBoneKeyframes);
    event_with_value!(set_ik_target_space, Events::SetIkTargetSpace, parent_id, i32);
    generic_event!(bind_to_skeleton, Events::BindToSkeleton);
    generic_event!(paint_weights, Events::PaintWeights);
    generic_event!(paint_lasso, Events::PaintLasso);
    generic_event!(toggle_paint_lasso, Events::TogglePaintLasso);
    event_with_value!(set_paint_mode, Events::SetPaintMode, mode, usize);
    event_with_value!(set_paint_radius, Events::SetPaintRadius, radius, f32);
    event_with_value!(set_paint_strength, Events::SetPaintStrength, strength, f32);
    generic_event!(clear_all_binds, Events::ClearAllBinds);
    generic_event!(add_bones_in_reach, Events::AddBonesInReach);
    generic_event!(unlock_selected_verts, Events::UnlockSelectedVerts);
    generic_event!(unlock_all_verts, Events::UnlockAllVerts);
    generic_event!(select_outside_verts, Events::SelectOutsideVerts);
    event_with_value!(toggle_envelope_weights, Events::ToggleEnvelopeWeights, toggle, usize);
    event_with_value!(set_max_influences, Events::SetMaxInfluences, count, u32);
    event_with_value!(toggle_envelope_open, Events::ToggleEnvelopeOpen, toggle, usize);
    generic_event!(remove_ik, Events::RemoveIk);
    event_with_value!(set_ik_chain, Events::SetIkChain, chain, u32);
    event_with_value!(toggle_ik_enabled, Events::ToggleIkEnabled, toggle, usize);

    pub fn open_modal(&mut self, loc_headline: &str, forced: bool) {
        self.events.push(Events::OpenModal);
        self.values.push(if forced { 1. } else { 0. });
        self.str_values.push(loc_headline.to_string());
    }

    pub fn select_bone(&mut self, bone_id: usize, from_renderer: bool) {
        self.events.push(Events::SelectBone);
        self.values.push(bone_id as f32);
        self.str_values.push(if from_renderer {
            "t".to_string()
        } else {
            "f".to_string()
        });
    }

    pub fn rename_bone(&mut self, bone_idx: usize, new_name: String) {
        self.events.push(Events::RenameBone);
        self.values.push(bone_idx as f32);
        self.str_values.push(new_name);
    }

    pub fn open_polar_modal(&mut self, polar_id: PolarId, headline: String) {
        self.events.push(Events::OpenPolarModal);
        self.values.push((polar_id as usize) as f32);
        self.str_values.push(headline);
    }

    pub fn toggle_pointer_on_ui(&mut self, toggle: bool) {
        self.events.push(Events::PointerOnUi);
        self.values.push(if toggle { 1. } else { 0. });
        self.str_values.push("".to_string());
    }

    pub fn drag_bone(&mut self, is_above: bool, point_id: usize, drag_id: usize) {
        self.events.push(Events::DragBone);
        self.values.push(if is_above { 1. } else { 0. });
        self.values.push(point_id as f32);
        self.values.push(drag_id as f32);
    }

    pub fn rename_animation(&mut self, anim_idx: usize, name: String) {
        self.events.push(Events::RenameAnim);
        self.values.push(anim_idx as f32);
        self.str_values.push(name);
    }

    pub fn rename_style(&mut self, style_idx: usize, name: String) {
        self.events.push(Events::RenameStyle);
        self.values.push(style_idx as f32);
        self.str_values.push(name);
    }

    pub fn toggle_anim_playing(&mut self, anim_idx: usize, playing: bool) {
        self.events.push(Events::ToggleAnimPlaying);
        self.values.push(anim_idx as f32);
        self.values.push(if playing { 1. } else { 0. });
    }

    pub fn toggle_style_active(&mut self, style_idx: usize, toggle: bool) {
        self.events.push(Events::ToggleStyleActive);
        self.values.push(style_idx as f32);
        self.values.push(if toggle { 1. } else { 0. });
    }

    pub fn move_style(&mut self, point_idx: usize, drag_idx: usize) {
        self.events.push(Events::MoveStyle);
        self.values.push(point_idx as f32);
        self.values.push(drag_idx as f32);
    }

    pub fn migrate_texture(&mut self, point_idx: usize, drag_idx: usize) {
        self.events.push(Events::MigrateTexture);
        self.values.push(point_idx as f32);
        self.values.push(drag_idx as f32);
    }

    pub fn rename_texture(&mut self, tex_idx: usize, new_name: String) {
        self.events.push(Events::RenameTex);
        self.values.push(tex_idx as f32);
        self.str_values.push(new_name);
    }

    pub fn move_texture(&mut self, old_idx: usize, new_idx: usize) {
        self.events.push(Events::MoveTexture);
        self.values.push(new_idx as f32);
        self.values.push(old_idx as f32);
    }

    pub fn toggle_bone_folded(&mut self, bone_idx: usize, folded: bool) {
        self.events.push(Events::ToggleBoneFolded);
        self.values.push(bone_idx as f32);
        self.values.push(if folded { 1. } else { 0. });
    }

    pub fn toggle_bone_anim_folded(&mut self, bone_idx: usize, folded: bool) {
        self.events.push(Events::ToggleBoneAnimFolded);
        self.values.push(bone_idx as f32);
        self.values.push(if folded { 1. } else { 0. });
    }

    pub fn edit_bone(
        &mut self,
        bone_id: i32,
        element: &AnimElement,
        value: f32,
        value_str: &str,
        anim_id: usize,
        anim_frame: i32,
    ) {
        self.events.push(Events::EditBone);
        self.values.push(bone_id as f32);
        self.values.push((element.clone() as usize) as f32);
        self.values.push(value as f32);
        self.values.push(anim_id as f32);
        self.values.push(anim_frame as f32);
        self.str_values.push(value_str.to_string());
    }

    pub fn set_bone_texture(&mut self, bone_id: usize, tex: String) {
        self.events.push(Events::SetBoneTexture);
        self.values.push(bone_id as f32);
        self.str_values.push(tex);
    }

    pub fn edit_camera(&mut self, pos_x: f32, pos_y: f32, zoom: f32) {
        self.events.push(Events::EditCamera);
        self.values.push(pos_x as f32);
        self.values.push(pos_y as f32);
        self.values.push(zoom as f32);
    }

    /// Set one field of the selected bone's envelope (`skin::set_envelope_field`).
    pub fn edit_envelope(&mut self, field: EnvelopeField, value: f32) {
        self.events.push(Events::EditEnvelope);
        self.values.push(field as usize as f32);
        self.values.push(value);
    }

    pub fn toggle_bind_pathing(&mut self, bind_idx: usize, toggle: bool) {
        self.events.push(Events::ToggleBindPathing);
        self.values.push(bind_idx as f32);
        self.values.push(if toggle { 1. } else { 0. });
    }

    /// Set a vertex's normalized share of `bone_id` on the selected mesh
    /// (`skin::edit_shares`); with `keep_listed` it stays in the bind at 0.
    pub fn set_vert_share(&mut self, vert_id: i32, bone_id: i32, share: f32, keep_listed: bool) {
        self.events.push(Events::SetVertShare);
        self.values.push(vert_id as f32);
        self.values.push(bone_id as f32);
        self.values.push(share);
        self.values.push(if keep_listed { 1. } else { 0. });
    }

    pub fn set_bind_weight(&mut self, bind_idx: u32, vert_idx: usize, weight: f32) {
        self.events.push(Events::SetBindWeight);
        self.values.push(bind_idx as f32);
        self.values.push(vert_idx as f32);
        self.values.push(weight);
    }

    pub fn open_file_err_modal(&mut self, err: String) {
        self.events.push(Events::OpenFileErrModal);
        self.values.push(-1.);
        self.str_values.push(err);
    }

    pub fn select_anim_frame(&mut self, frame: usize, select_keyframes: bool, perma_shift: bool) {
        self.events.push(Events::SelectAnimFrame);
        self.values.push(frame as f32);
        self.values.push(if select_keyframes { 1. } else { 0. });
        self.values.push(if perma_shift { 1. } else { 0. });
    }

    pub fn delete_keyframe_line(&mut self, bone_id: usize, element: &AnimElement) {
        self.events.push(Events::DeleteKeyframeLine);
        self.values.push(bone_id as f32);
        self.values.push((element.clone() as usize) as f32);
    }

    pub fn set_export_clear_color(&mut self, r: f32, g: f32, b: f32) {
        self.events.push(Events::SetExportClearColor);
        self.values.push(r as f32);
        self.values.push(g as f32);
        self.values.push(b as f32);
    }

    pub fn update_keyframe_transition(
        &mut self,
        frame: i32,
        is_in: bool,
        handle: Vec2,
        preset: i32,
    ) {
        self.events.push(Events::UpdateKeyframeTransition);
        self.values.push(frame as f32);
        self.values.push(if is_in { 1. } else { 0. });
        self.values.push(handle.x);
        self.values.push(handle.y);
        self.values.push(preset as f32);
    }

    pub fn select_vertex(&mut self, id: i32, force_append: bool) {
        self.events.push(Events::SelectVertex);
        self.values.push(id as f32);
        self.values.push(if force_append { 1. } else { 0. });
    }

    pub fn edit_vertex_pos(&mut self, vert_id: u32, x: f32, y: f32) {
        self.events.push(Events::EditVertexPos);
        self.values.push(vert_id as f32);
        self.values.push(x as f32);
        self.values.push(y as f32);
    }

    pub fn edit_vertex_uv(&mut self, vert_id: u32, x: f32, y: f32) {
        self.events.push(Events::EditVertexUV);
        self.values.push(vert_id as f32);
        self.values.push(x as f32);
        self.values.push(y as f32);
    }

    pub fn set_export_tex_padding(&mut self, padding: Vec2) {
        self.events.push(Events::SetExportTexPadding);
        self.values.push(padding.x);
        self.values.push(padding.y);
    }

    pub fn trim_texture(&mut self, style_idx: usize, tex_idx: usize) {
        self.events.push(Events::TrimTexture);
        self.values.push(style_idx as f32);
        self.values.push(tex_idx as f32);
    }

    pub fn toggle_sel_tex(&mut self, tex_id: i32, select: bool) {
        self.events.push(Events::ToggleSelectedTexture);
        self.values.push(tex_id as f32);
        self.values.push(if select { 1. } else { 0. });
    }

    pub fn move_animation(&mut self, hov_id: i32, drag_id: i32) {
        self.events.push(Events::MoveAnimation);
        self.values.push(hov_id as f32);
        self.values.push(drag_id as f32);
    }
}

#[derive(Default, Clone)]
pub struct SelectionState {
    pub bone_idx: usize,
    pub bone_ids: Vec<i32>,
    pub tex_ids: Vec<i32>,
    pub style_id: i32,
    pub bind: i32,
    pub anim: usize,
    pub anim_frame: i32,
    pub vert_ids: Vec<usize>,
    pub hovering_vert_id: i32,
    pub hovering_tri_dur: i32,
    pub hovering_line_dur: i32,
    pub hovering_bone_id: i32,
    /// the selected render camera's id
    pub camera: Option<i32>,
}

impl SelectionState {
    pub fn only_root_bones(&self, bones: &Vec<Bone>) -> Vec<i32> {
        let mut c_bone_ids = self.bone_ids.clone();
        c_bone_ids.retain(|id| {
            let bone = bones.iter().find(|b| b.id == *id);
            if bone == None {
                return false;
            }
            !self.bone_ids.contains(&bone.unwrap().parent_id)
        });
        c_bone_ids
    }
}

#[derive(Default)]
pub struct Shared {
    pub armature: Armature,
    pub input: InputStates,
    pub ui: Ui,
    pub undo_states: UndoStates,
    pub renderer: Renderer,
    pub events: EventState,
    pub camera: Camera,
    pub selections: SelectionState,
    pub edit_mode: EditMode,
    pub config: Config,
    pub copy_buffer: CopyBuffer,
    pub last_autosave: f32,
    pub screenshot_res: Vec2,

    // buffered armature from imported PSD
    pub psd_armature: Armature,

    /// a frame sequence export in progress (docs/FRAME_SEQUENCES.md §8.3)
    pub sequence_job: Option<crate::export_sequence::Job>,

    /// the skinning agent's state between tool calls (docs/AI_SKINNING.md)
    pub agent: crate::agent::AgentState,
}

// generate non-clashing id
pub fn generate_id(ids: Vec<i32>) -> i32 {
    let mut idx = 0;
    while idx == does_id_exist(idx, ids.clone()) {
        idx += 1;
    }
    return idx;
}

fn does_id_exist(id: i32, ids: Vec<i32>) -> i32 {
    for this_id in ids {
        if this_id == id {
            return id;
        }
    }
    return -1;
}

// serde stuff

fn default_neg_one() -> i32 {
    -1
}

fn default_one() -> f32 {
    1.
}

fn default_scale() -> Vec2 {
    Vec2::new(1., 1.)
}

fn gridline_default() -> i32 {
    500
}

pub fn default_tint() -> TintColor {
    TintColor::new(1., 1., 1., 1.)
}

fn default_0_alpha() -> Color {
    Color::new(0, 0, 0, 0)
}

fn is_neg_one(value: &i32) -> bool {
    *value == -1
}

fn is_max(value: &f32) -> bool {
    *value == f32::MAX
}

fn is_zero(value: &f32) -> bool {
    *value == 0.
}

fn is_u32_zero(value: &u32) -> bool {
    *value == 0
}

fn is_color_empty(value: &Color) -> bool {
    *value == Color::new(0, 0, 0, 0)
}

fn are_verts_empty(value: &Vec<Vertex>) -> bool {
    *value == vec![]
}

fn are_indices_empty<T: std::cmp::PartialEq<Vec<u32>>>(value: &T) -> bool {
    *value == vec![]
}

fn is_tint_white<T: std::cmp::PartialEq<TintColor>>(value: &T) -> bool {
    *value == TintColor::new(1., 1., 1., 1.)
}

fn are_weights_empty<T: std::cmp::PartialEq<Vec<BoneBind>>>(value: &T) -> bool {
    *value == vec![]
}

fn are_anims_empty(value: &Vec<Animation>) -> bool {
    *value == vec![]
}

fn is_str_empty(value: &String) -> bool {
    value == ""
}

fn is_false(value: &bool) -> bool {
    *value == false
}

fn is_vec2_max(value: &Vec2) -> bool {
    *value == Vec2::new(f32::MAX, f32::MAX)
}

pub fn f32_as_bool(value: f32) -> bool {
    value == 1.
}

pub fn bool_as_f32(value: bool) -> f32 {
    if value {
        1.
    } else {
        0.
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn config_path() -> std::path::PathBuf {
    directories_next::ProjectDirs::from("com", "keyternity", "keyternity")
        .map(|proj_dirs| proj_dirs.data_dir().join("config.json"))
        .unwrap()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn color_path() -> std::path::PathBuf {
    directories_next::ProjectDirs::from("com", "keyternity", "keyternity")
        .map(|proj_dirs| proj_dirs.data_dir().join("colors.json"))
        .unwrap()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn keys_path() -> std::path::PathBuf {
    directories_next::ProjectDirs::from("com", "keyternity", "keyternity")
        .map(|proj_dirs| proj_dirs.data_dir().join("keys.json"))
        .unwrap()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn recents_path() -> std::path::PathBuf {
    directories_next::ProjectDirs::from("com", "keyternity", "keyternity")
        .map(|proj_dirs| proj_dirs.data_dir().join("recent_files.json"))
        .unwrap()
}
