//! Core user interface (UI) logic.
use egui::{Color32, Context, Shadow, Stroke};
use modal::modal_x;

use crate::*;

#[rustfmt::skip]
pub trait EguiUi {
    fn skf_button(&mut self, text: impl Into<egui::WidgetText>) -> egui::Response;
    fn sized_skf_button(&mut self, size: impl Into<egui::Vec2>, text: impl Into<egui::WidgetText>) -> egui::Response;
    fn gradient(&mut self, rect: egui::Rect, top: Color32, bottom: Color32);
    fn clickable_label(&mut self, text: impl Into<egui::WidgetText>) -> egui::Response;
    fn text_input(&mut self,id: String, shared_ui: &mut crate::Ui, value: String, options: Option<TextInputOptions>) -> (bool, String, egui::Response);
    fn float_input(&mut self, id: String, shared_ui: &mut crate::Ui, value: f32, modifier: f32, options: Option<TextInputOptions>) -> (bool, f32, egui::Response);
    fn debug_rect(&mut self, rect: egui::Rect);
    fn context_rename(&mut self, shared_ui: &mut crate::Ui, config: &Config, id: String);
    fn context_delete(&mut self, shared_ui: &mut crate::Ui, config: &Config, events: &mut EventState, loc_code: &str, polar_id: PolarId);
    fn context_button(&mut self, text: &str, config: &Config) -> egui::Response;
}

/// The `main` of this module.
pub fn draw(
    context: &Context,
    shared_ui: &mut crate::Ui,
    input: &InputStates,
    selections: &mut SelectionState,
    config: &mut Config,
    events: &mut EventState,
    edit_mode: &mut EditMode,
    camera: &Camera,
    armature: &mut Armature,
    copy_buffer: &CopyBuffer,
) {
    shared_ui.context_menu.keep = false;

    let sel = selections.clone();

    context.set_cursor_icon(shared_ui.cursor_icon);
    shared_ui.cursor_icon = egui::CursorIcon::Default;

    default_styling(context, &config);

    // context menu
    let is_different = shared_ui.context_menu.id != shared_ui.context_menu.last_id;
    let is_closed = shared_ui.context_menu.id == "";
    if is_different || is_closed {
        // (-1, -1) pos is used to reset menu width
        shared_ui.context_menu.pos = Vec2::new(-1., -1.);
        shared_ui.context_menu.last_id = shared_ui.context_menu.id.clone();
    } else if !shared_ui.context_menu.hide {
        let pos = shared_ui.context_menu.pos;
        let area = egui::Area::new("context_menu".into())
            .fixed_pos(Vec2::new(pos.x, pos.y))
            .order(egui::Order::Foreground);
        area.show(context, |ui| {
            let id = shared_ui.context_menu.id.clone();
            let frame = egui::Frame::popup(ui.style());
            let response = frame.show(ui, |ui| {
                if shared_ui.context_menu.pos == Vec2::new(-1., -1.) {
                    // menu width won't re-adjust if it's bigger than its content,
                    // so reset it
                    ui.set_width(0.);

                    // get last mouse pos, to stick menu on
                    if let Some(pointer) = context.input_mut(|i| i.pointer.latest_pos()) {
                        shared_ui.context_menu.pos = pointer.into();
                    }

                    // don't draw menu yet, since it'll be at (-1, -1) in this frame
                    return;
                }
                let s = &selections;
                let cb = &copy_buffer;
                context_menu_content(config, shared_ui, events, ui, id, &armature, &s, &cb);
            });

            // close if clicked out of it
            if ui.input(|i| i.pointer.any_click()) && !response.response.contains_pointer() {
                shared_ui.context_menu.close();
            }
        });
    }

    // apply individual element styling once, then immediately go back to default
    macro_rules! style_once {
        ($func:expr) => {
            $func;
            default_styling(context, &config);
        };
    }

    if let Some(_pos) = context.pointer_latest_pos() {
        //if shared_ui.mobile {
        //    context
        //        .debug_painter()
        //        .circle_filled(_pos, 2., egui::Color32::GREEN);
        //}
    }

    // load UI icons
    let ik_bytes = include_bytes!("../assets/lucysir_ik.png");
    load_png(&mut shared_ui.ik_img, ik_bytes, "lucysir_ik", context);
    let lock_bytes = include_bytes!("../assets/lock.png");
    load_png(&mut shared_ui.lock_img, lock_bytes, "lock", context);
    if shared_ui.toolbar_icons.is_empty() {
        let bytes = include_bytes!("../assets/toolbar_icons.png");
        let strip = image::load_from_memory(bytes).unwrap();
        let size = strip.height();
        for i in 0..strip.width() / size {
            let img = strip.crop_imm(i * size, 0, size, size).into_rgba8();
            let color_image = egui::ColorImage::from_rgba_unmultiplied(
                [img.width() as usize, img.height() as usize],
                img.as_flat_samples().as_slice(),
            );
            let name = format!("toolbar_icon_{i}");
            let tex = context.load_texture(name, color_image, Default::default());
            shared_ui.toolbar_icons.push(tex);
        }
    }
    let icon_size = 200;
    if shared_ui.icon_images.len() == 0 {
        // default animation icon file (baked-in)
        let default_img =
            image::load_from_memory(include_bytes!("../assets/anim_icons.png")).unwrap();
        let mut full_img = default_img.clone();

        #[cfg(not(target_arch = "wasm32"))]
        {
            // attempt to load a custom assets/anim_icons.png. If failed, use default
            if let Ok(custom) =
                ImageReader::open("./assets/anim_icons_test.png").and_then(|file| Ok(file.decode()))
            {
                full_img = custom.unwrap()
            }
        }

        if full_img.height() < default_img.height() && full_img.width() < default_img.width() {
            full_img = default_img;
        }

        let mut x = 0;
        while full_img.width() > 0 && x < full_img.width() - 1 {
            let img = full_img.crop_imm(x, 0, icon_size, icon_size).into_rgba8();
            x += icon_size;
            let color_image = egui::ColorImage::from_rgba_unmultiplied(
                [img.width() as usize, img.height() as usize],
                img.as_flat_samples().as_slice(),
            );
            let name = format!("anim_icon_{}", x.to_string());
            let tex = context.load_texture(name, color_image, Default::default());
            shared_ui.icon_images.push(tex);
        }
    }
    if !shared_ui.startup_window {
        camera_bar(context, config, shared_ui, camera, events);
    }

    if !shared_ui.startup_window {
        render_bar(context, config, shared_ui, events, armature);
    }

    if shared_ui.polar_modal {
        modal::polar_modal(context, &config, shared_ui, events);
    }
    if shared_ui.modal {
        modal::modal(context, shared_ui, &config);
    }
    if shared_ui.styles_modal {
        styles_modal::draw(
            context, shared_ui, config, camera, armature, selections, events, input,
        );
    }
    if shared_ui.settings_modal {
        settings_modal::draw(shared_ui, config, camera, events, context);
    }
    if shared_ui.startup_window {
        startup_window::startup_modal(context, shared_ui, events, &config);
    }
    if shared_ui.atlas_modal {
        atlas_modal::draw(
            context, config, selections, armature, shared_ui, input, events,
        );
    }
    if shared_ui.export_modal {
        export_modal::draw(context, shared_ui, &edit_mode, config, events, armature);
    }
    if shared_ui.lang_import_modal {
        modal::lang_import_modal(context, shared_ui, &config, events);
    }
    if shared_ui.feedback_modal {
        modal::feedback_modal(context, shared_ui, &config, events);
    }
    #[cfg(not(target_arch = "wasm32"))]
    if shared_ui.checking_update {
        modal::modal(context, shared_ui, &config);
        // latest release on Keyternity's GitHub (404 = nothing released yet)
        let url = "https://api.github.com/repos/inviti8/keyternity/releases/latest";
        let request = ureq::get(url)
            .header("User-Agent", "Keyternity")
            .header("Accept", "application/vnd.github+json");
        let latest: Result<Option<String>, ()> = match request.call() {
            Ok(mut data) => data
                .body_mut()
                .read_to_string()
                .ok()
                .and_then(|body| serde_json::from_str::<serde_json::Value>(&body).ok())
                .and_then(|json| json["tag_name"].as_str().map(|t| Some(t.to_string())))
                .ok_or(()),
            Err(ureq::Error::StatusCode(404)) => Ok(None),
            Err(_) => Err(()),
        };

        let this_ver_str = format!("v{}", env!("CARGO_PKG_VERSION"));
        match latest {
            Err(()) => events.open_modal("startup.error_update", false),
            Ok(Some(ver_str)) if ver_str.trim() != this_ver_str.trim() => {
                let loc = "startup.update_available";
                let str = shared_ui.loc(loc).replace("$ver", &ver_str);
                events.open_polar_modal(PolarId::NewUpdate, str);
            }
            Ok(_) => events.open_modal("startup.no_updates", false),
        }

        shared_ui.checking_update = false;
    }
    let buffer = &copy_buffer;
    style_once!(top_panel(
        context, config, shared_ui, events, selections, armature, camera, edit_mode, buffer
    ));

    if edit_mode.anim_open {
        #[rustfmt::skip]
        style_once!(keyframe_editor::draw(context, shared_ui, input, armature, config, selections, events, &edit_mode, camera));
    }

    style_once!(armature_window::draw(
        context, events, config, armature, selections, edit_mode, shared_ui, camera
    ));

    let min_default_size = 210.;
    let mut max_size = min_default_size;
    if selections.bone_idx != usize::MAX {
        max_size = 250.;
    } else if selections.anim_frame != -1 {
        max_size = 250.;
    }

    let mut enable_bone_panel = true;
    if let Some(_) = armature.sel_bone(&sel) {
        enable_bone_panel = !edit_mode.setting_ik_target && !edit_mode.setting_bind_bone;
    }

    // get current properties of selected bone, including animations
    let mut selected_bone = Bone::default();
    if selections.bone_idx != usize::MAX && selections.bone_idx < armature.bones.len() {
        selected_bone = armature.sel_bone(&sel).unwrap().clone();

        if edit_mode.anim_open && selections.anim != usize::MAX {
            let frame = selections.anim_frame;
            let animated_bones = armature.animate(selections.anim, frame, None);
            selected_bone = animated_bones[selections.bone_idx].clone();
        }
    }

    let bone_panel_id = "Bone";
    let mut side_panel = egui::SidePanel::right(bone_panel_id)
        .resizable(false)
        .default_width(max_size);
    if config.layout == UiLayout::Left {
        side_panel = egui::SidePanel::left(bone_panel_id)
            .resizable(true)
            .default_width(max_size);
    }
    let panel = side_panel.show(context, |ui| {
        ui.set_width(min_default_size);
        ui.add_enabled_ui(enable_bone_panel, |ui| {
            let gradient = config.colors.gradient.into();
            ui.gradient(ui.ctx().content_rect(), Color32::TRANSPARENT, gradient);

            let scroll_area = egui::ScrollArea::vertical()
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
            scroll_area.show(ui, |ui| {
                if shared_ui.last_selected == "bone" {
                    let bone = selected_bone.clone();
                    // the path comes first while its tool is in use
                    let path_tool = edit_mode.tool == Tool::MotionPath;
                    if path_tool {
                        crate::path_ui::panel(ui, shared_ui, armature, selections, edit_mode, events);
                        ui.add_space(10.);
                        ui.separator();
                    }
                    bone_panel::draw(
                        bone, ui, selections, shared_ui, armature, config, events, &input,
                        edit_mode,
                    );
                    if !path_tool {
                        ui.add_space(10.);
                        ui.separator();
                        crate::path_ui::panel(ui, shared_ui, armature, selections, edit_mode, events);
                    }
                } else if shared_ui.last_selected == "keyframe" {
                    keyframe_panel::draw(ui, &selections, &armature, events, shared_ui, config);
                } else if shared_ui.last_selected == "camera" {
                    camera_ui::panel(ui, shared_ui, config, &armature, &selections, events);
                } else if armature.bones.len() > 1 {
                    ui.heading("Armature Shortcuts");
                    ui.add_space(10.);
                    let next_bone = shared_ui.loc("settings_modal.keyboard.next_bone");
                    let prev_bone = shared_ui.loc("settings_modal.keyboard.prev_bone");
                    let bone_fold = shared_ui.loc("settings_modal.keyboard.toggle_bone_fold");
                    keyboard_shortcut(ui, next_bone, config.keys.next_bone);
                    keyboard_shortcut(ui, prev_bone, config.keys.prev_bone);
                    keyboard_shortcut(ui, bone_fold, config.keys.toggle_bone_fold);
                } else {
                    ui.add_space(5.);
                    empty_armature_starters(shared_ui, config, ui);
                }
            });
        });
        shared_ui.bone_panel_rect = Some(ui.min_rect());
    });
    draw_resizable_panel(bone_panel_id, panel, events, context, camera);

    if !shared_ui.startup_window {
        toolbar(context, armature, selections, edit_mode, events, camera, shared_ui, config);
        envelope_labels(context, shared_ui, config, events);
    }
    shared_ui.canvas_rect = Some(context.available_rect());
    // face rigs: mask and control tracks (docs/LIP_SYNC.md §6.5)
    if !shared_ui.startup_window {
        face_ui::landmark_dots(context, shared_ui, config, camera, armature, selections);
        face_panel::draw(context, shared_ui, config, armature, selections, edit_mode, events);
    }
    // render cameras, over the canvas (docs/FRAME_SEQUENCES.md §4.2)
    let on_camera = !shared_ui.startup_window
        && camera_ui::overlay(context, shared_ui, config, camera, armature, selections, edit_mode, events);

    // the selected bone's motion path (docs/MOTION_PATH.md §5)
    let on_camera = on_camera
        || !shared_ui.startup_window && crate::path_ui::overlay(context, shared_ui, config, camera, armature, selections, edit_mode, events);

    // navigation tool cursors, over the canvas
    if !camera.on_ui {
        match edit_mode.tool {
            Tool::Pan if input.left_down => shared_ui.cursor_icon = egui::CursorIcon::Grabbing,
            Tool::Pan => shared_ui.cursor_icon = egui::CursorIcon::Grab,
            Tool::Zoom if input.holding_alt => shared_ui.cursor_icon = egui::CursorIcon::ZoomOut,
            Tool::Zoom => shared_ui.cursor_icon = egui::CursorIcon::ZoomIn,
            Tool::Pen => shared_ui.cursor_icon = egui::CursorIcon::Crosshair,
            _ => {}
        }
    }

    // adjust bar positions
    let bone_panel = shared_ui.bone_panel_rect.unwrap();
    // bars sit under the toolbar, which sits under the menu bar
    let top_panel = shared_ui.toolbar_rect.or(shared_ui.top_panel_rect).unwrap();
    let armature_panel = shared_ui.armature_panel_rect.unwrap();
    let keyframe_panel = shared_ui.keyframe_panel_rect;
    match config.layout {
        UiLayout::Split => {
            shared_ui.anim_bar.pos.x = bone_panel.left() - shared_ui.anim_bar.scale.x - 21.;
            shared_ui.anim_bar.pos.y = top_panel.bottom() - 1.;

            shared_ui.edit_bar.pos = Vec2::new(armature_panel.right(), top_panel.bottom());

            shared_ui.render_bar.pos.x = armature_panel.right() + 7.;
            shared_ui.camera_bar.pos.x =
                bone_panel.left() - shared_ui.camera_bar.scale.x - ((6. * 3.3) as f32).ceil();
            if keyframe_panel != None && edit_mode.anim_open {
                shared_ui.render_bar.pos.y = keyframe_panel.unwrap().top();
                shared_ui.camera_bar.pos.y = keyframe_panel.unwrap().top();
            } else {
                shared_ui.render_bar.pos.y = context.content_rect().bottom();
                shared_ui.camera_bar.pos.y = context.content_rect().bottom();
            }
            shared_ui.render_bar.pos.y -= shared_ui.render_bar.scale.y + 15.;
            shared_ui.camera_bar.pos.y -= shared_ui.camera_bar.scale.y + 15.;
        }
        UiLayout::Right => {
            shared_ui.edit_bar.pos.x = bone_panel.left() - shared_ui.edit_bar.scale.x - 28.;
            shared_ui.edit_bar.pos.y = top_panel.bottom();

            shared_ui.anim_bar.pos = Vec2::new(0., top_panel.bottom());

            shared_ui.render_bar.pos.x = 0.;
            shared_ui.camera_bar.pos.x = bone_panel.left() - shared_ui.camera_bar.scale.x - 21.;
            if keyframe_panel != None && edit_mode.anim_open {
                shared_ui.render_bar.pos.y = keyframe_panel.unwrap().top();
                shared_ui.camera_bar.pos.y = keyframe_panel.unwrap().top();
            } else {
                shared_ui.render_bar.pos.y = context.content_rect().bottom();
                shared_ui.camera_bar.pos.y = context.content_rect().bottom();
            }
            shared_ui.render_bar.pos.y -= shared_ui.render_bar.scale.y + 15.;
            shared_ui.camera_bar.pos.y -= shared_ui.camera_bar.scale.y + 15.;
        }
        UiLayout::Left => {
            shared_ui.edit_bar.pos.x = bone_panel.right();
            shared_ui.edit_bar.pos.y = top_panel.bottom();

            shared_ui.anim_bar.pos.x = context.content_rect().right() - shared_ui.anim_bar.scale.x;
            shared_ui.anim_bar.pos.y = top_panel.bottom();

            shared_ui.render_bar.pos.x = bone_panel.right() + 7.;
            shared_ui.camera_bar.pos.x =
                context.content_rect().right() - shared_ui.camera_bar.scale.x - 15.;
            if keyframe_panel != None && edit_mode.anim_open {
                shared_ui.render_bar.pos.y = keyframe_panel.unwrap().top();
                shared_ui.camera_bar.pos.y = keyframe_panel.unwrap().top();
            } else {
                shared_ui.render_bar.pos.y = context.content_rect().bottom();
                shared_ui.camera_bar.pos.y = context.content_rect().bottom();
            }
            shared_ui.render_bar.pos.y -= shared_ui.render_bar.scale.y + 15.;
            shared_ui.camera_bar.pos.y -= shared_ui.camera_bar.scale.y + 15.;
        }
    }

    if selections.bone_idx != usize::MAX {
        bone_pivot_bar(
            context, armature, selections, edit_mode, events, shared_ui, config,
        );
    }

    if armature.bones.len() > 0 {
        animate_bar(context, shared_ui, edit_mode, events);
    }

    // check if mouse is on ui
    //
    // this check always returns false on mouse click, so it's only checked when the mouse isn't clicked
    let over_ui = context.is_pointer_over_area() || on_camera;
    if !input.left_down && camera.on_ui != over_ui {
        events.toggle_pointer_on_ui(over_ui);
    }

    // show ID of vertex being hovered
    if selections.hovering_vert_id != -1 && !camera.on_ui {
        let mouse = input.mouse / shared_ui.scale;
        let pos = egui::Pos2::new(mouse.x, mouse.y - 13.);
        let str = format!("#{}", selections.hovering_vert_id);
        let painter = context.debug_painter();
        painter.debug_text(pos, egui::Align2::CENTER_CENTER, egui::Color32::GREEN, str);
    }

    // show hovered bone's name
    let hbid = selections.hovering_bone_id;
    let sel_bone = armature.sel_bone(selections);
    if hbid != -1 && !camera.on_ui && (sel_bone == None || hbid != sel_bone.unwrap().id) {
        let mouse = input.mouse / shared_ui.scale;
        let bone = armature.bones.iter().find(|b| b.id == hbid);
        context.debug_painter().debug_text(
            egui::Pos2::new(mouse.x, mouse.y - 13.),
            egui::Align2::CENTER_CENTER,
            egui::Color32::GREEN,
            bone.unwrap().name.to_string(),
        );
    }

    // show hovering triangle helpers
    if selections.hovering_tri_dur > 25 {
        let mouse = input.mouse / shared_ui.scale;
        let pos = egui::Pos2::new(mouse.x, mouse.y - 20.);
        let str = shared_ui.loc("bone_panel.mesh_deformation.hovering_tri_tooltip");
        let painter = context.debug_painter();
        painter.debug_text(pos, egui::Align2::CENTER_CENTER, egui::Color32::GREEN, str);
    }

    // show hovering line helpers
    if selections.hovering_line_dur > 25 {
        let mouse = input.mouse / shared_ui.scale;
        let pos = egui::Pos2::new(mouse.x, mouse.y - 20.);
        let str = shared_ui.loc("bone_panel.mesh_deformation.hovering_line_tooltip");
        let painter = context.debug_painter();
        painter.debug_text(pos, egui::Align2::CENTER_CENTER, egui::Color32::GREEN, str);
    }

    macro_rules! helper_text {
        ($text:expr, $offset:expr) => {
            let align = egui::Align2::CENTER_CENTER;
            //let font = egui::FontId::default();
            let mouse_pos = input.mouse / shared_ui.scale + $offset;
            let painter = context.debug_painter();

            //// drop-shadow
            //let gap = 1.;
            //let pos = (mouse_pos + Vec2::new(gap, gap)).into();
            //painter.text(pos, align, $text, font.clone(), egui::Color32::BLACK);

            // helper text
            let point_col = config.colors.center_point.into();
            painter.debug_text(mouse_pos.into(), align, point_col, $text);
        };
    }

    if armature.sel_bone(&sel) == None {
        return;
    }

    // show which temporary mode will activate on press
    if !input.left_down {
        if let Some(temporary) = &edit_mode.temporary {
            if *temporary == EditModes::Move {
                helper_text!("Drag to Move", Vec2::new(0., -10.));
            } else if *temporary == EditModes::Rotate {
                helper_text!("Drag to Rotate", Vec2::new(0., -10.));
            } else if *temporary == EditModes::Scale {
                helper_text!("Drag to Scale", Vec2::new(0., -10.));
            }
        }
    }

    // show rotation/scale values (either bone or pivot) above cursor
    if selections.bone_ids.len() == 1 {
        if edit_mode.is_rotating {
            let offset = Vec2::new(50., 0.);
            let rot = if edit_mode.editing_pivot {
                selected_bone.pivot_rot
            } else {
                selected_bone.rot
            } / 3.14
                * 180.;
            let formatted = (rot * 100.).round() / 100.;
            helper_text!(formatted.to_string() + "°", offset);
        } else if edit_mode.is_scaling {
            let offset = Vec2::new(50., 0.);
            let scale = if edit_mode.editing_pivot {
                selected_bone.pivot_scale
            } else {
                selected_bone.scale
            };

            let formatted = (scale.x * 100.).round() / 100.;
            let mut padding = "";
            if formatted.to_string() == "1" {
                padding = ".00";
            }
            let helper_str = format!("⏵ w: {}{}", formatted.to_string(), padding);
            helper_text!(helper_str.to_string(), offset);

            let offset = Vec2::new(-1., -38.);
            let formatted = (scale.y * 100.).round() / 100.;
            let mut padding = "";
            if formatted.to_string() == "1" {
                padding = ".00";
            }
            let helper_str = format!("h: {}{}\n     ⏶", &formatted.to_string(), padding);
            helper_text!(helper_str.to_string(), offset);
        }
    }
}

pub fn process_inputs(
    context: &Context,
    input: &mut InputStates,
    shared_ui: &mut crate::Ui,
    config: &Config,
    edit_mode: &mut EditMode,
    events: &mut EventState,
    camera: &Camera,
    selections: &SelectionState,
    armature: &mut Armature,
) {
    shared_ui.last_pressed = None;

    context.input_mut(|i| {
        input.holding_mod = i.modifiers.command;
        input.holding_shift = i.modifiers.shift;
        input.holding_alt = i.modifiers.alt;
        if shared_ui.rename_id == "" {
            kb_inputs(
                i, shared_ui, events, config, selections, edit_mode, armature, camera,
            );
        }
        shared_ui.last_pressed = i.keys_down.iter().last().copied();

        // UI elements should not receive left click if context menu is open
        if shared_ui.context_menu.id == "" {
            if shared_ui.mobile {
                input.left_clicked = i.pointer.any_click();
            } else {
                input.left_clicked = i.pointer.primary_clicked();
            }
        }

        input.right_clicked = i.pointer.secondary_clicked();
        input.right_down = i.pointer.secondary_down();

        if shared_ui.mobile {
            input.left_clicked = i.pointer.any_click();
            input.left_pressed = i.pointer.any_pressed();
            input.left_down = i.pointer.any_down();
        } else {
            input.left_down = i.pointer.primary_down();
            input.left_pressed = i.pointer.primary_pressed();
        }

        if input.left_pressed {
            input.mouse_init = Some(input.mouse);
        }
        if i.pointer.primary_released() {
            input.mouse_init = None;
        }
        if input.left_down {
            input.mouse_prev_left = input.mouse;
        } else {
            shared_ui.started_edit_dragging = false;
        }
        input.mouse_prev = input.mouse;

        if let Some(mouse) = i.pointer.latest_pos() {
            input.mouse = mouse.into();
            input.mouse *= shared_ui.scale;
        }

        shared_ui.edited_dragging = false;

        // disabled: no dragging on web for now, until cursor locking is figured out
        let can_drag;
        #[cfg(not(target_arch = "wasm32"))]
        {
            can_drag = true;
        }
        #[cfg(target_arch = "wasm32")]
        {
            can_drag = false;
        }

        // don't record prev mouse on first frame of touch as it
        // goes all over the place
        if i.any_touches() && i.pointer.primary_pressed() {
            input.mouse_prev = input.mouse;
        }

        if i.raw_scroll_delta.y != 0. {
            input.scroll_delta = i.raw_scroll_delta.y;

            let timeline_mod = config.keys.timeline_zoom_mode.modifiers;
            let timeline_mode = i.modifiers.matches_any(timeline_mod);
            if timeline_mode && shared_ui.pointer_on_timeline {
                // the timeline zooms itself (keyframe_editor::navigate)
            } else if !camera.on_ui {
                events.cam_zoom_scroll();
            }
        }

        edit_mode.sel_time += i.time as f32 - edit_mode.time;
        edit_mode.time = i.time as f32;

        // dragging inputs
        let drag_mod = shared_ui.drag_modifier;
        if !(can_drag && shared_ui.rename_id != "" && input.mouse_init != None && drag_mod != 0.) {
            return;
        }
        let vel = input.mouse - input.mouse_prev;
        if !(shared_ui.edit_value != None && vel.x.abs() > 0.) {
            return;
        }
        if let Ok(mut output) = shared_ui.edit_value.as_ref().unwrap().parse::<f32>() {
            #[cfg(target_arch = "wasm32")]
            {
                output += vel.x * shared_ui.drag_modifier;
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let diff = input.mouse_init.unwrap() - input.mouse;
                output -= diff.x * shared_ui.drag_modifier;
            }
            *shared_ui.edit_value.as_mut().unwrap() = output.to_string();

            // since save_edited_bone won't save on drag, this will be set to true on
            // the frame after save_edited_bone() has been called
            shared_ui.edited_dragging = shared_ui.started_edit_dragging;

            // save bone just before beginning the drag (not for other fields, such as
            // a render camera's, which make their own undo steps)
            if !shared_ui.started_edit_dragging {
                if selections.bone_idx != usize::MAX {
                    events.save_edited_bone(selections.bone_idx);
                }
                shared_ui.started_edit_dragging = true;
            }
        }
    });

    // de-focus input if it has dragging enabled.
    // prevents dragging from persisting outside of the input
    if input.left_pressed && shared_ui.drag_modifier != 0. {
        shared_ui.drag_modifier = 0.;
        context.memory_mut(|m| {
            m.request_focus("".into());
        });
    }
}

pub fn kb_inputs(
    input: &mut egui::InputState,
    shared_ui: &mut crate::Ui,
    events: &mut EventState,
    config: &Config,
    selections: &SelectionState,
    edit_mode: &EditMode,
    #[allow(unused_variables)] armature: &Armature,
    #[allow(unused_variables)] camera: &Camera,
) {
    mouse_button_as_key(input, egui::PointerButton::Primary, egui::Key::F31);
    mouse_button_as_key(input, egui::PointerButton::Secondary, egui::Key::F32);
    mouse_button_as_key(input, egui::PointerButton::Middle, egui::Key::F33);
    mouse_button_as_key(input, egui::PointerButton::Extra1, egui::Key::F34);
    mouse_button_as_key(input, egui::PointerButton::Extra2, egui::Key::F35);

    // cancel key
    let ui = &shared_ui;
    #[rustfmt::skip]
    let modal_open = ui.styles_modal || ui.polar_modal || ui.settings_modal
        || ui.export_modal || ui.lang_import_modal || ui.feedback_modal;
    let scale_key = egui::KeyboardShortcut::new(egui::Modifiers::NONE, egui::Key::S);
    if shared_ui.pointer_on_timeline && edit_mode.anim_open && !shared_ui.selected_keyframes.is_empty()
        && input.consume_shortcut(&scale_key)
    {
        shared_ui.timeline_scale_start = true;
    }
    if input.consume_shortcut(&config.keys.cancel) {
        if shared_ui.timeline_scale.is_some() {
            shared_ui.timeline_scale = None;
        } else if shared_ui.context_menu.id != "" && !shared_ui.context_menu.hide {
            shared_ui.context_menu.close();
        } else if edit_mode.setting_ik_target {
            events.toggle_setting_ik_target(0);
        } else if edit_mode.setting_bind_bone {
            events.toggle_setting_bind_bone(0);
        } else if shared_ui.modal {
            shared_ui.modal = false;
        } else if shared_ui.polar_modal {
            shared_ui.polar_modal = false;
        } else if !modal_open && edit_mode.tool == Tool::Pen {
            // discards pending cuts; with none, unselects as usual
            events.pen_cancel();
        } else if modal_open {
            shared_ui.styles_modal = false;
            shared_ui.settings_modal = false;
            shared_ui.atlas_modal = false;
            shared_ui.export_modal = false;
            shared_ui.feedback_modal = false;
            shared_ui.lang_input = "".to_string();
        } else {
            events.unselect_all();
        }
        shared_ui.context_menu.id = "".to_string();
    }

    if shared_ui.feedback_modal {
        return;
    }

    // Pen keys, ahead of the shortcuts they'd otherwise trigger (Backspace, C)
    if edit_mode.tool == Tool::Pen && !modal_open {
        if input.consume_key(egui::Modifiers::NONE, egui::Key::Enter) {
            events.pen_apply();
        }
        if input.consume_shortcut(&config.keys.delete) {
            events.pen_backspace();
        }
        if input.consume_key(egui::Modifiers::NONE, egui::Key::C) {
            events.toggle_pen_angle_lock();
        }
    }

    if input.consume_shortcut(&config.keys.undo) {
        events.undo();
    }
    if input.consume_shortcut(&config.keys.redo) {
        events.redo();
    }

    if input.consume_shortcut(&config.keys.zoom_in_camera) {
        events.cam_zoom_in();
    }
    if input.consume_shortcut(&config.keys.zoom_out_camera) {
        events.cam_zoom_out();
    }

    if !shared_ui.startup_window && input.consume_shortcut(&config.keys.delete) {
        let last = shared_ui.last_selected.as_str();

        // delete selected bone(s)
        if let (Some(id), "camera") = (selections.camera, last) {
            events.delete_camera(id);
        } else if last == "bone" {
            events.open_polar_modal(PolarId::DeleteBone, shared_ui.loc("polar.delete_bone"));
            shared_ui.context_menu.id = format!("bone_{}", selections.bone_idx);
        } else if last == "anim" {
            events.open_polar_modal(PolarId::DeleteAnim, shared_ui.loc("polar.delete_anim"));
            shared_ui.context_menu.id = format!("anim_{}", selections.anim);
        } else if last == "style" {
            events.open_polar_modal(PolarId::DeleteStyle, shared_ui.loc("polar.delete_style"));
            shared_ui.context_menu.id = format!("style_{}", selections.style_id);
        } else if last == "texture" {
            events.open_polar_modal(
                PolarId::DeleteSelectedTextures,
                shared_ui.loc("polar.delete_tex"),
            );
            shared_ui.context_menu.id = format!("tex_{}", selections.style_id);
        }
    }

    if input.consume_shortcut(&config.keys.save) {
        #[cfg(target_arch = "wasm32")]
        {
            let saving = shared_ui.saving.lock().unwrap().clone();
            utils::save_web(armature, camera, edit_mode, saving);
        }
        #[cfg(not(target_arch = "wasm32"))]
        utils::save_native(shared_ui);
    }

    // before Ctrl+E, which would match it too
    if input.consume_shortcut(&export_modal::EXPORT_AGAIN) && !export_modal::export_again(shared_ui) {
        events.open_export_modal();
    }
    if input.consume_shortcut(&config.keys.export) {
        events.open_export_modal();
    }

    #[cfg(not(target_arch = "wasm32"))]
    if input.consume_shortcut(&config.keys.save_as) && !shared_ui.startup_window {
        shared_ui.save_path = None;
        utils::save_native(shared_ui);
    }

    if input.consume_shortcut(&config.keys.open) {
        #[cfg(not(target_arch = "wasm32"))]
        utils::open_import_dialog(&shared_ui.file_path, &shared_ui.file_type);
        #[cfg(target_arch = "wasm32")]
        crate::clickFileInput(false);
    }

    // use egui events for copy/paste if they're default,
    // and consume_shortcut if otherwise
    let is_copy_default = config.keys.copy == Config::default().keys.copy;
    let is_paste_default = config.keys.paste == Config::default().keys.paste;
    for event in &input.events {
        if is_copy_default && *event == egui::Event::Copy {
            events.global_copy();
        }
        if is_paste_default {
            if let egui::Event::Paste(_) = event {
                events.global_paste();
            }
        }
    }
    if !is_copy_default && input.consume_shortcut(&config.keys.copy) {
        events.global_copy();
    }
    if !is_paste_default && input.consume_shortcut(&config.keys.paste) {
        events.global_paste();
    }

    // Shift+E: consumed before Scale's E would be, since it's E plus a modifier
    if input.consume_shortcut(&config.keys.tool_envelope) {
        events.set_tool(Tool::Envelope as usize);
    }
    // Shift+W, likewise before Rotate's W
    if input.consume_shortcut(&config.keys.tool_paint_weights) {
        events.set_tool(Tool::PaintWeights as usize);
    }
    // the Motion Path tool, on and off (Animation mode, with a bone selected)
    if input.consume_shortcut(&config.keys.tool_motion_path) && edit_mode.anim_open && armature.sel_bone(selections).is_some() && selections.anim != usize::MAX {
        let on = edit_mode.tool == Tool::MotionPath;
        events.set_tool(if on { Tool::Transform } else { Tool::MotionPath } as usize);
    }
    // brush size while painting weights
    if edit_mode.tool == Tool::PaintWeights {
        if input.key_pressed(egui::Key::OpenBracket) {
            events.set_paint_radius(edit_mode.paint_radius / 1.2);
        }
        if input.key_pressed(egui::Key::CloseBracket) {
            events.set_paint_radius(edit_mode.paint_radius * 1.2);
        }
    }
    if input.consume_shortcut(&config.keys.transform_move) {
        events.edit_mode_move();
    }
    if input.consume_shortcut(&config.keys.transform_rotate) {
        events.edit_mode_rotate();
    }
    if input.consume_shortcut(&config.keys.transform_scale) {
        events.edit_mode_scale();
    }
    if input.consume_shortcut(&config.keys.toggle_edit_pivot) {
        events.toggle_editing_pivot();
    }
    if input.consume_shortcut(&config.keys.toggle_animation) && armature.bones.len() > 0 {
        events.toggle_anim_panel_open(if edit_mode.anim_open { 0 } else { 1 });
    }

    let mod_key = &config.keys.edit_modifier.modifiers;
    let holding_edit_mod = input.modifiers.matches_any(*mod_key);
    if holding_edit_mod && !edit_mode.holding_edit_mod {
        events.toggle_edit_modifying(1);
    } else if !holding_edit_mod && edit_mode.holding_edit_mod {
        events.toggle_edit_modifying(0);
    }

    if input.consume_shortcut(&config.keys.next_bone) && armature.bones.len() > 0 {
        let mut idx;
        if selections.bone_idx == usize::MAX {
            idx = armature.bones.len() - 1;
        } else {
            idx = if selections.bone_idx == 0 {
                armature.bones.len() - 1
            } else {
                selections.bone_idx - 1
            };
        }
        while armature.is_bone_folded(armature.bones[idx].id) {
            idx = idx.overflowing_sub(1).0;
            if idx == usize::MAX {
                break;
            }
        }
        events.select_bone(idx, false);
    }

    if input.consume_shortcut(&config.keys.prev_bone) && armature.bones.len() > 0 {
        let mut idx;
        if selections.bone_idx == usize::MAX {
            idx = 0;
        } else {
            let is_last = selections.bone_idx == armature.bones.len() - 1;
            idx = if is_last { 0 } else { selections.bone_idx + 1 };
        }
        while armature.is_bone_folded(armature.bones[idx].id) {
            idx += 1;
            if idx > armature.bones.len() - 1 {
                idx = 0;
                break;
            }
        }
        events.select_bone(idx, false);
    }

    if input.consume_shortcut(&config.keys.toggle_bone_fold) {
        let bone = &armature.sel_bone(selections);
        if *bone != None {
            events.toggle_bone_folded(selections.bone_idx, !bone.unwrap().folded);
        }
    }

    if input.consume_shortcut(&config.keys.extrude_bone) {
        events.extrude_bone();
    }
    if input.consume_shortcut(&config.keys.tool_pan) {
        events.set_tool(Tool::Pan as usize);
    }
    // consumed before Pen's K would be, since it's K plus a modifier
    let has_tex = armature.sel_bone(selections).map_or(false, |b| armature.tex_of(b.id) != None);
    if input.consume_shortcut(&config.keys.tool_eraser) && has_tex {
        events.set_tool(Tool::Eraser as usize);
    }
    if input.consume_shortcut(&config.keys.tool_pen) && has_tex {
        events.set_tool(Tool::Pen as usize);
    }

    // over the timeline, Home fits the animation and Shift+Home the selected keys
    let fit_keys = egui::KeyboardShortcut::new(egui::Modifiers::SHIFT, config.keys.fit_view.logical_key);
    if shared_ui.pointer_on_timeline && edit_mode.anim_open && input.consume_shortcut(&fit_keys) {
        shared_ui.timeline_fit = Some(true);
    }
    if input.consume_shortcut(&config.keys.fit_view) {
        if shared_ui.pointer_on_timeline && edit_mode.anim_open {
            shared_ui.timeline_fit = Some(false);
        } else {
            events.fit_view();
        }
    }

    if input.consume_shortcut(&config.keys.toggle_edit_vertices) {
        let bone = armature.sel_bone(selections);
        if bone != None && armature.tex_of(bone.unwrap().id) != None {
            events.toggle_editing_mesh();
        }
    }

    let snap_key = &config.keys.edit_snap.modifiers;
    let holding_edit_snap = input.modifiers.matches_any(*snap_key);
    if holding_edit_snap && !edit_mode.holding_edit_snap {
        events.toggle_edit_snapping(1);
    } else if !holding_edit_snap && edit_mode.holding_edit_snap {
        events.toggle_edit_snapping(0);
    }

    if edit_mode.editing_pivot && !edit_mode.editing_pivot {
        events.toggle_edit_alt(1);
    } else if !edit_mode.editing_pivot && edit_mode.editing_pivot {
        events.toggle_edit_alt(0);
    }
}

pub fn mouse_button_as_key(
    input: &mut egui::InputState,
    button: egui::PointerButton,
    fake_key: egui::Key,
) {
    if !input.pointer.button_down(button) {
        input.keys_down.remove(&fake_key);
        return;
    }

    if input.pointer.button_pressed(button) {
        input.keys_down.insert(fake_key);
        input.events.push(egui::Event::Key {
            key: fake_key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        });
    }

    if input.pointer.button_released(button) {
        input.keys_down.remove(&fake_key);
        input.events.push(egui::Event::Key {
            key: fake_key,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        });
    }
}

fn context_menu_content(
    config: &Config,
    shared_ui: &mut crate::Ui,
    events: &mut EventState,
    ui: &mut egui::Ui,
    context_id: String,
    armature: &Armature,
    selections: &SelectionState,
    copy_buffer: &CopyBuffer,
) {
    let raw_split = shared_ui.context_id_parsed();
    let split: Vec<String> = raw_split.iter().map(|s| s.to_string()).collect();
    let id = &split[0];
    if id == "bone" {
        ui.context_rename(shared_ui, &config, context_id.clone());
        let delete_bone = PolarId::DeleteBone;
        ui.context_delete(shared_ui, &config, events, "delete_bone", delete_bone);
        if ui.context_button("Copy Bone", &config).clicked() {
            events.copy_bone(split[1].parse().unwrap());
            shared_ui.context_menu.close();
        }
        if copy_buffer.bones.len() > 0 && ui.context_button("Paste Bone", &config).clicked() {
            events.paste_bone(split[1].parse().unwrap());
            shared_ui.context_menu.close();
        }
        if ui.context_button("New Parent", &config).clicked() {
            events.create_parent_bone(split[1].parse().unwrap());
            shared_ui.context_menu.close();
        }
    } else if id == "style" {
        ui.context_rename(shared_ui, config, context_id);
        let str = "delete_style";
        ui.context_delete(shared_ui, config, events, str, PolarId::DeleteStyle);
        if ui.context_button("Export", &config).clicked() {
            // setting export_style_id will initiate the style exporting process
            shared_ui.export_style_id = split[1].parse().unwrap();
            #[cfg(not(target_arch = "wasm32"))]
            {
                utils::open_style_dialog(&shared_ui.export_style_path);
            }
            shared_ui.context_menu.close();
        }
    } else if id == "tex" {
        ui.context_rename(shared_ui, &config, context_id);
        let polar_id = PolarId::DeleteSelectedTextures;
        ui.context_delete(shared_ui, &config, events, "delete_tex", polar_id);
        let style_idx = armature
            .styles
            .iter()
            .position(|style| style.id == selections.style_id);
        if ui.context_button("Trim", config).clicked() {
            events.trim_texture(style_idx.unwrap(), split[1].parse().unwrap());
            shared_ui.context_menu.close();
        }
    } else if id == "anim" {
        ui.context_rename(shared_ui, config, context_id);
        let del_anim = PolarId::DeleteAnim;
        ui.context_delete(shared_ui, config, events, "delete_anim", del_anim);
        let duplicate_str = shared_ui.loc("keyframe_editor.duplicate");
        if ui.context_button(&duplicate_str, config).clicked() {
            events.duplicate_anim(split[1].parse().unwrap());
            shared_ui.context_menu.close();
        }
    } else if id == "keyframe" {
        if ui.context_button("Copy Keyframe(s)", &config).clicked() {
            events.copy_selected_keyframes();
            shared_ui.context_menu.close();
        }
        if copy_buffer.keyframes.len() > 0
            && ui.context_button("Paste Keyframe(s)", &config).clicked()
        {
            events.paste_keyframes_on_frame(split[3].parse().unwrap());
            shared_ui.context_menu.close();
        }
        // two or more keys over some time can repeat on their own layer
        let frames: Vec<i32> = shared_ui.selected_keyframes.iter().map(|k| k.frame).collect();
        if frames.iter().min() != frames.iter().max() {
            for (key, ping_pong) in [("loop_keys", false), ("ping_pong_keys", true)] {
                let label = shared_ui.loc(&format!("keyframe_editor.{key}"));
                let tip = shared_ui.loc(&format!("keyframe_editor.{key}_desc"));
                if ui.context_button(&label, &config).on_hover_text(tip).clicked() {
                    events.loop_keys(&shared_ui.selected_keyframes, ping_pong);
                    shared_ui.context_menu.close();
                }
            }
        }
        if ui.context_button("Delete Keyframe(s)", &config).clicked() {
            events.delete_selected_keyframes();
            shared_ui.context_menu.close();
        }
        if ui.context_button(&shared_ui.loc("keyframe_editor.scale_keys"), &config).clicked() {
            shared_ui.timeline_scale_start = true;
            shared_ui.context_menu.close();
        }
        if ui.context_button(&shared_ui.loc("keyframe_editor.scale_keys_typed"), &config).clicked() {
            shared_ui.scale_dialog = Some(1.);
            shared_ui.context_menu.close();
        }
    } else if id == "shape" {
        let bone_id: i32 = split[1].parse().unwrap_or(-1);
        let shape: i32 = split.get(2).and_then(|s| s.parse().ok()).unwrap_or(0);
        let l = |shared_ui: &crate::Ui, k: &str| shared_ui.loc(&format!("bone_panel.shapes.{k}"));
        ui.context_rename(shared_ui, config, context_id.clone());
        if ui.context_button(&l(shared_ui, "duplicate"), &config).clicked() {
            events.duplicate_shape(bone_id, shape, false);
            shared_ui.context_menu.close();
        }
        let tip = l(shared_ui, "mirror_desc");
        if ui.context_button(&l(shared_ui, "mirror"), &config).on_hover_text(tip).clicked() {
            events.duplicate_shape(bone_id, shape, true);
            shared_ui.context_menu.close();
        }
        if ui.context_button(&l(shared_ui, "delete"), &config).clicked() {
            events.delete_shape(bone_id, shape);
            shared_ui.context_menu.close();
        }
    } else if id == "layer" {
        let i: usize = split[1].parse().unwrap_or(0);
        if i > 0 {
            ui.context_rename(shared_ui, config, context_id.clone());
            if ui.context_button(&shared_ui.loc("keyframe_editor.layer_settings_open"), &config).clicked() {
                shared_ui.layer_settings = Some(i);
                shared_ui.context_menu.close();
            }
            let n = armature.sel_anim(&selections).map_or(0, |a| a.layers.len());
            if i + 1 < n && ui.context_button(&shared_ui.loc("keyframe_editor.layer_up"), &config).clicked() {
                events.move_layer(i, 1);
                shared_ui.context_menu.close();
            }
            if i > 1 && ui.context_button(&shared_ui.loc("keyframe_editor.layer_down"), &config).clicked() {
                events.move_layer(i, -1);
                shared_ui.context_menu.close();
            }
            if ui.context_button(&shared_ui.loc("keyframe_editor.layer_duplicate"), &config).clicked() {
                events.duplicate_layer(i);
                shared_ui.context_menu.close();
            }
            if ui.context_button(&shared_ui.loc("keyframe_editor.layer_merge_down"), &config).clicked() {
                events.merge_layer_down(i);
                shared_ui.context_menu.close();
            }
            if ui.context_button(&shared_ui.loc("keyframe_editor.layer_delete"), &config).clicked() {
                events.delete_layer(i);
                shared_ui.context_menu.close();
            }
        }
        if ui.context_button(&shared_ui.loc("keyframe_editor.layer_flatten"), &config).clicked() {
            events.flatten_layers();
            shared_ui.context_menu.close();
        }
    } else if id == "kfrow" {
        // a timeline row: kfrow_{bone}_g_{group} or kfrow_{bone}_e_{element}
        let bone_id: i32 = split[1].parse().unwrap_or(-1);
        let n: usize = split.get(3).and_then(|s| s.parse().ok()).unwrap_or(0);
        let kind = split.get(2).map(|s| s.as_str()).unwrap_or("");
        let group = if kind == "g" { timeline_rows::Group::from_index(n) } else { None };
        // a shape's row: kfrow_{bone}_s_{shape id}
        let shape_row = (kind == "s").then_some(n as i32);
        let element = if kind == "e" { AnimElement::from_repr(n) } else { None };
        let anim = armature.sel_anim(&selections).unwrap();
        let in_row = |kf: &&Keyframe| {
            kf.bone_id == bone_id
                && match (group, shape_row) {
                    (Some(g), _) => timeline_rows::Group::of(&kf.element) == g,
                    (_, Some(s)) => kf.element == AnimElement::ShapeWeight && kf.shape == s,
                    _ => Some(&kf.element) == element.as_ref(),
                }
        };
        if ui.context_button(&shared_ui.loc("keyframe_editor.select_row"), &config).clicked() {
            shared_ui.selected_keyframes = anim.keyframes.iter().filter(in_row).cloned().collect();
            shared_ui.last_selected = "keyframe".to_string();
            shared_ui.context_menu.close();
        }
        // a generator on this channel, on the active layer (or a new additive one)
        let numeric = match group {
            Some(timeline_rows::Group::Position) => Some(AnimElement::PositionX),
            Some(timeline_rows::Group::Rotation) => Some(AnimElement::Rotation),
            Some(timeline_rows::Group::Scale) => Some(AnimElement::ScaleX),
            Some(timeline_rows::Group::Tint) => Some(AnimElement::TintA),
            Some(_) => None,
            None => element.clone().filter(|e| layers::NUMERIC.contains(e)),
        };
        if let Some(el) = numeric {
            if ui.context_button(&shared_ui.loc("keyframe_editor.add_generator"), &config).clicked() {
                let gen = Generator { bone_id, element: el, ..Default::default() };
                if anim.active_layer > 0 {
                    let mut layer = anim.layers[anim.active_layer].clone();
                    layer.generators.push(gen);
                    events.set_layer(anim.active_layer, &layer, true);
                    shared_ui.layer_settings = Some(anim.active_layer);
                } else {
                    let new = anim.layers.len().max(1);
                    events.add_layer(LayerMode::Additive);
                    let name = shared_ui.loc("keyframe_editor.layer_settings.procedural");
                    let layer = AnimLayer { name, mode: LayerMode::Additive, generators: vec![gen], ..Default::default() };
                    events.set_layer(new, &layer, false);
                    shared_ui.layer_settings = Some(new);
                }
                shared_ui.context_menu.close();
            }
        }
        if shape_row.is_some() && ui.context_button(&shared_ui.loc("keyframe_editor.delete_row"), &config).clicked() {
            // a shape's keys: as selected keys (undoable)
            shared_ui.selected_keyframes = anim.keyframes.iter().filter(in_row).cloned().collect();
            events.delete_selected_keyframes();
            shared_ui.context_menu.close();
        } else if shape_row.is_none() && ui.context_button(&shared_ui.loc("keyframe_editor.delete_row"), &config).clicked() {
            shared_ui.deleting_line_bone_id = bone_id;
            shared_ui.deleting_group = group;
            if let Some(el) = element.filter(|_| group.is_none()) {
                shared_ui.deleting_line_element = el;
            }
            let line = shared_ui.loc("polar.delete_keyframe_line");
            events.open_polar_modal(PolarId::DeleteKeyframeLine, line);
            shared_ui.context_menu.close();
        }
    } else if id == "kfline" {
        // copy option, if there are any keyframes in this frame
        let frame: i32 = split[1].parse().unwrap();
        let anim = armature.sel_anim(&selections).unwrap();
        let has_kf = anim.keyframes.iter().find(|kf| kf.frame == frame) != None;

        // paste option, if there are keyframes in copy buffer
        if copy_buffer.keyframes.len() > 0
            && ui.context_button("Paste Keyframes", &config).clicked()
        {
            events.paste_keyframes_on_frame(split[1].parse().unwrap());
            shared_ui.context_menu.close();
        }

        // immediately close menu if there's nothing to show
        if !has_kf && copy_buffer.keyframes.len() == 0 {
            shared_ui.context_menu.close();
        }
    } else if id == "armature" {
        if copy_buffer.bones.len() > 0 && ui.context_button("Paste Bones", &config).clicked() {
            events.paste_bone(usize::MAX);
            shared_ui.context_menu.close();
        }
        if copy_buffer.bones.len() == 0 {
            shared_ui.context_menu.close();
        }
    }
}

fn top_panel(
    egui_ctx: &Context,
    config: &Config,
    shared_ui: &mut crate::Ui,
    events: &mut EventState,
    selections: &SelectionState,
    armature: &Armature,
    camera: &Camera,
    edit_mode: &EditMode,
    copy_buffer: &CopyBuffer,
) {
    let panel = egui::TopBottomPanel::top("top_bar").frame(egui::Frame {
        fill: config.colors.main.into(),
        stroke: Stroke::new(0., config.colors.main),
        inner_margin: egui::Margin::default(),
        outer_margin: egui::Margin::default(),
        ..Default::default()
    });
    panel.show(egui_ctx, |ui| {
        ui.set_max_height(20.);
        let mut offset = 0.;
        if shared_ui.startup_window {
            shared_ui.top_panel_rect = Some(ui.min_rect());
            return;
        }
        egui::MenuBar::new().ui(ui, |ui| {
            menu_file_button(
                ui,
                &config,
                shared_ui,
                events,
                &selections,
                &armature,
                edit_mode,
                &camera,
            );
            menu_edit_button(ui, &config, &shared_ui, events, copy_buffer);
            menu_view_button(ui, &config, &shared_ui, events, edit_mode);

            macro_rules! title {
                ($title:expr) => {
                    egui::RichText::new($title).color(config.colors.text)
                };
            }

            let str_settings = title!(&shared_ui.loc("top_bar.settings"));
            let button = ui.menu_button(str_settings, |ui| ui.close());
            if button.response.clicked() {
                shared_ui.settings_modal = true;
            }

            let s_ui = &shared_ui;

            ui.menu_button(title!(&shared_ui.loc("top_bar.help.heading")), |ui| {
                ui.set_width(90.);
                let str_user_docs = &shared_ui.loc("top_bar.help.user_docs");
                if top_bar_button(ui, str_user_docs, None, &mut offset, config, true, s_ui)
                    .clicked()
                {
                    utils::open_docs("");
                }
                let str_support = &shared_ui.loc("top_bar.help.support");
                if top_bar_button(ui, str_support, None, &mut offset, config, true, s_ui).clicked()
                {
                    utils::open_docs("more/support");
                }
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let str_binary = &shared_ui.loc("top_bar.help.binary_folder");
                    if top_bar_button(ui, str_binary, None, &mut offset, config, true, s_ui)
                        .clicked()
                    {
                        match open::that(utils::bin_path()) {
                            Err(_) => {}
                            Ok(file) => file,
                        };
                    }
                }

                #[cfg(not(target_arch = "wasm32"))]
                {
                    let str_config = &shared_ui.loc("top_bar.help.config_folder");
                    if top_bar_button(ui, str_config, None, &mut offset, config, true, s_ui)
                        .clicked()
                    {
                        match open::that(config_path().parent().unwrap()) {
                            Err(_) => {}
                            Ok(file) => file,
                        };
                    }
                }
            });

            let str_feedback = title!(&shared_ui.loc("top_bar.feedback"));
            let button = ui.menu_button(str_feedback, |ui| ui.close());
            if button.response.clicked() {
                shared_ui.feedback_modal = true;
            }

            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if shared_ui.warnings.len() == 0 {
                        return;
                    }
                    ui.add_space(10.);
                    let count = egui::RichText::new(shared_ui.warnings.len().to_string() + " ⚠")
                        .color(config.colors.warning_text);
                    let pointing_hand = egui::CursorIcon::PointingHand;
                    let header = ui
                        .add(egui::Button::selectable(false, count))
                        .on_hover_cursor(pointing_hand);
                    if header.clicked() {
                        shared_ui.warnings_open = !shared_ui.warnings_open;
                    }
                    if !shared_ui.warnings_open {
                        return;
                    }
                    let bg = egui::LayerId::background();

                    // flash warning frame for clarity.
                    // this occurs when clicking on the warning label in export modal
                    let flash = if let Some(timer) = shared_ui.flash_warn_timer {
                        let dur = 1000.;
                        let curr = dur - timer.elapsed().as_millis() as f32;
                        Color::new(
                            (100. * (curr / dur)) as u8,
                            (100. * (curr / dur)) as u8,
                            (100. * (curr / dur)) as u8,
                            0,
                        )
                    } else {
                        Color::new(0, 0, 0, 0)
                    };

                    let frame = egui::Frame {
                        corner_radius: 0.into(),
                        fill: (config.colors.main + flash).into(),
                        inner_margin: egui::Margin::same(5),
                        stroke: egui::Stroke::new(1., config.colors.light_accent),
                        // shadow helps warning popup stand out from right-side panel
                        shadow: egui::Shadow {
                            offset: [7, 7],
                            blur: 10,
                            spread: 0,
                            color: egui::Color32::BLACK,
                        },
                        ..Default::default()
                    };
                    let popup = egui::Popup::new("warnings".into(), ui.ctx().clone(), &header, bg)
                        .frame(frame);
                    popup.show(|ui| {
                        ui.set_width(350.);
                        ui.heading(shared_ui.loc("warnings.heading"))
                            .on_hover_text(shared_ui.loc("warnings.desc"));
                        modal_x(ui, [0., 0.].into(), || {
                            shared_ui.warnings_open = false;
                        });
                        ui.add_space(5.);
                        for w in 0..shared_ui.warnings.len() {
                            let warning = shared_ui.warnings[w].clone();

                            egui::Frame::new().show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.set_height(21.);
                                    ui.add_space(5.);
                                    warnings::warning_line(
                                        ui, &warning, shared_ui, &armature, config, events,
                                    );
                                });
                            });

                            if w != shared_ui.warnings.len() - 1 {
                                ui.separator();
                            }
                        }
                    });
                })
            })
        });

        shared_ui.top_panel_rect = Some(ui.min_rect());
    });
}

impl EguiUi for egui::Ui {
    fn skf_button(&mut self, text: impl Into<egui::WidgetText>) -> egui::Response {
        self.add(egui::Button::new(text).corner_radius(egui::CornerRadius::ZERO))
            .on_hover_cursor(egui::CursorIcon::PointingHand)
    }

    fn sized_skf_button(
        &mut self,
        size: impl Into<egui::Vec2>,
        text: impl Into<egui::WidgetText>,
    ) -> egui::Response {
        self.add_sized(
            size,
            egui::Button::new(text).corner_radius(egui::CornerRadius::ZERO),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand)
    }

    fn gradient(&mut self, rect: egui::Rect, top: Color32, bottom: Color32) {
        let mut mesh = egui::Mesh::default();

        mesh.colored_vertex(rect.left_top(), top);
        mesh.colored_vertex(rect.right_top(), top);
        mesh.colored_vertex(rect.left_bottom(), bottom);
        mesh.colored_vertex(rect.right_bottom(), bottom);

        mesh.add_triangle(0, 2, 3);
        mesh.add_triangle(0, 3, 1);

        self.painter().add(egui::Shape::mesh(mesh));
    }

    fn clickable_label(&mut self, text: impl Into<egui::WidgetText>) -> egui::Response {
        let hand = egui::CursorIcon::PointingHand;
        let label = self
            .add(egui::Button::selectable(false, text))
            .on_hover_cursor(hand);

        if label.contains_pointer() || label.has_focus() {
            return label.highlight();
        }

        label
    }

    fn context_button(&mut self, text: &str, config: &Config) -> egui::Response {
        let self_width = self.available_width();
        let button = self
            .allocate_ui([0., 0.].into(), |ui| {
                ui.set_min_width(self_width);
                ui.set_height(20.);
                let width = ui.available_width();
                let mut col = config.colors.main;
                if ui.ui_contains_pointer() {
                    col = config.colors.light_accent;
                }
                egui::Frame::new().fill(col.into()).show(ui, |ui| {
                    ui.style_mut().interaction.selectable_labels = false;
                    ui.set_min_width(width);
                    ui.set_height(20.);
                    ui.horizontal(|ui| {
                        ui.add_space(5.);
                        ui.label(text);
                        ui.add_space(5.);
                    });
                });
            })
            .response
            .interact(egui::Sense::click());

        button
    }

    fn text_input(
        &mut self,
        id: String,
        shared_ui: &mut crate::Ui,
        mut value: String,
        mut options: Option<TextInputOptions>,
    ) -> (bool, String, egui::Response) {
        let input: egui::Response;

        // setup default options, as well as size (separately since it depends on UI width)
        if options == None {
            options = Some(TextInputOptions::default());
        }
        if options.as_ref().unwrap().size == Vec2::ZERO {
            options.as_mut().unwrap().size = Vec2::new(self.available_width(), 20.);
        }

        // if the input was out of focus due to selecting another, save the value
        if shared_ui.last_rename_id != shared_ui.rename_id && shared_ui.last_rename_id == id {
            let singleline =
                egui::TextEdit::singleline(shared_ui.last_edit_value.as_mut().unwrap())
                    .hint_text(options.as_ref().unwrap().placeholder.clone());
            input = self.add_sized(options.as_ref().unwrap().size, singleline);
            shared_ui.last_rename_id = "".to_string();
            return (true, shared_ui.last_edit_value.clone().unwrap(), input);
        }

        if options.as_ref().unwrap().focus && !shared_ui.input_focused {
            shared_ui.edit_value = Some(value.clone());
        }

        if shared_ui.rename_id != id {
            input = self.add_sized(
                options.as_ref().unwrap().size,
                egui::TextEdit::singleline(&mut value)
                    .hint_text(options.as_ref().unwrap().placeholder.clone()),
            );
            // extract value as a string and store it with edit_value
            if input.has_focus() {
                shared_ui.edit_value = Some(value.clone());
                shared_ui.rename_id = id.to_string();
                if shared_ui.mobile {
                    open_mobile_input(shared_ui.edit_value.clone().unwrap());
                }
            }
        } else {
            let singleline = egui::TextEdit::singleline(shared_ui.edit_value.as_mut().unwrap())
                .hint_text(options.as_ref().unwrap().placeholder.clone());
            input = self.add_sized(options.as_ref().unwrap().size, singleline);

            // save this as the last edited input, so its value can be saved if focus is lost
            // due to selecting another input
            shared_ui.last_edit_value = shared_ui.edit_value.clone();
            shared_ui.last_rename_id = shared_ui.rename_id.clone();

            let mut entered = false;

            // if input modal is closed, consider the value entered
            if shared_ui.mobile {
                #[cfg(target_arch = "wasm32")]
                {
                    shared_ui.edit_value = Some(getEditInput());
                    if !isModalActive("edit-input-modal".to_string()) {
                        entered = true;
                    }
                }
            }

            if self.input(|i| i.key_pressed(egui::Key::Escape)) {
                shared_ui.input_focused = false;
                shared_ui.rename_id = "".to_string();
                shared_ui.last_rename_id = "".to_string();
                return (false, value, input);
            } else if self.input(|i| i.key_pressed(egui::Key::Enter)) {
                entered = true;
            }

            if input.lost_focus() {
                entered = true;
                shared_ui.rename_id = "".to_string();
            }

            if entered {
                let mut final_value = shared_ui.edit_value.as_ref().unwrap();
                if final_value == "" {
                    final_value = &options.as_ref().unwrap().default;
                }
                shared_ui.input_focused = false;
                shared_ui.rename_id = "".to_string();
                shared_ui.last_rename_id = "".to_string();
                return (true, final_value.clone(), input);
            }
        }

        if options.as_ref().unwrap().focus && !shared_ui.input_focused {
            shared_ui.input_focused = true;
            input.request_focus();
            shared_ui.edit_value = Some(value.clone());
            if shared_ui.mobile {
                open_mobile_input(shared_ui.edit_value.clone().unwrap());
            }
        }

        (false, value, input)
    }

    // helper for editable float inputs
    fn float_input(
        &mut self,
        id: String,
        shared_ui: &mut crate::Ui,
        value: f32,
        modifier: f32,
        mut options: Option<TextInputOptions>,
    ) -> (bool, f32, egui::Response) {
        let default_size = Vec2::new(40., 20.);
        if options == None {
            options = Some(TextInputOptions {
                size: default_size,
                ..Default::default()
            })
        } else if options.as_ref().unwrap().size == Vec2::new(0., 0.) {
            options.as_mut().unwrap().size = default_size;
        }

        let mod_value = (value * modifier).to_string();
        let (edited, mut str_value, input) =
            self.text_input(id.clone(), shared_ui, mod_value, options.clone());
        if edited {
            shared_ui.rename_id = "".to_string();
            shared_ui.last_rename_id = "".to_string();
            if str_value == "" {
                str_value = "0".to_string();
            }

            match str_value.parse::<f32>() {
                Ok(output) => return (true, output / modifier, input),
                Err(_) => return (false, value, input),
            }
        }

        if shared_ui.rename_id == id {
            shared_ui.drag_modifier = options.as_ref().unwrap().drag_modifier;
            // save edit if dragging input
            if shared_ui.edited_dragging && options.unwrap().drag_modifier != 0. {
                match shared_ui.edit_value.as_ref().unwrap().parse::<f32>() {
                    Ok(output) => return (true, output / modifier, input),
                    Err(_) => return (false, value, input),
                }
            }
        }

        (false, value, input)
    }

    fn debug_rect(&mut self, rect: egui::Rect) {
        self.painter().rect_stroke(
            rect,
            egui::CornerRadius::ZERO,
            egui::Stroke::new(1., egui::Color32::RED),
            egui::StrokeKind::Outside,
        );
    }

    fn context_rename(&mut self, shared_ui: &mut crate::Ui, config: &Config, id: String) {
        let str = shared_ui.loc("rename");
        if self.context_button(&str, config).clicked() {
            shared_ui.rename_id = id;
            shared_ui.context_menu.close();
        };
    }

    fn context_delete(
        &mut self,
        shared_ui: &mut crate::Ui,
        config: &Config,
        events: &mut EventState,
        loc_code: &str,
        polar_id: PolarId,
    ) {
        let str = shared_ui.loc("delete");
        if self.context_button(&str, config).clicked() {
            let str_del = &shared_ui.loc(&format!("polar.{}", loc_code)).clone();
            events.open_polar_modal(polar_id, str_del.to_string());

            // only hide the menu, as anim id is still needed for modal
            shared_ui.context_menu.hide = true;
        }
    }
}

pub fn create_ui_texture(
    bytes: Vec<u8>,
    has_alpha: bool,
    ctx: &Context,
    name: &str,
) -> Option<egui::TextureHandle> {
    let thumb_img;
    if let Ok(data) = image::load_from_memory(&bytes) {
        thumb_img = data;
    } else {
        return None;
    }

    let (size, pixels) = if has_alpha {
        let rgba = thumb_img.into_rgba8();
        let size = [rgba.width() as usize, rgba.height() as usize];
        (size, rgba.into_raw())
    } else {
        let rgb = thumb_img.into_rgb8();
        let size = [rgb.width() as usize, rgb.height() as usize];
        (size, rgb.into_raw())
    };

    let color_image = if has_alpha {
        egui::ColorImage::from_rgba_unmultiplied(size, &pixels)
    } else {
        egui::ColorImage::from_rgb(size, &pixels)
    };

    let ui_tex = ctx.load_texture(name, color_image, Default::default());

    Some(ui_tex)
}

fn menu_file_button(
    ui: &mut egui::Ui,
    config: &Config,
    shared_ui: &mut crate::Ui,
    events: &mut EventState,
    selections: &SelectionState,
    armature: &Armature,
    #[allow(unused_variables)] edit_mode: &EditMode,
    #[allow(unused_variables)] camera: &Camera,
) {
    let mut offset = 0.;
    let title =
        egui::RichText::new(&shared_ui.loc("top_bar.file.heading")).color(config.colors.text);
    ui.menu_button(title, |ui| {
        ui.set_width(125.);

        macro_rules! top_bar_button {
            ($name:expr, $kb:expr) => {
                top_bar_button(ui, $name, $kb, &mut offset, &config, true, &shared_ui)
            };
        }

        let str_open = &shared_ui.loc("top_bar.file.open");
        if top_bar_button!(str_open, Some(&config.keys.open)).clicked() {
            #[cfg(not(target_arch = "wasm32"))]
            utils::open_import_dialog(&shared_ui.file_path, &shared_ui.file_type);
            #[cfg(target_arch = "wasm32")]
            crate::clickFileInput(false);
            ui.close();
        }
        let str_save = &shared_ui.loc("top_bar.file.save");
        if top_bar_button!(str_save, Some(&config.keys.save)).clicked() {
            #[cfg(target_arch = "wasm32")]
            utils::save_web(
                armature,
                camera,
                edit_mode,
                shared_ui.saving.lock().unwrap().clone(),
            );
            #[cfg(not(target_arch = "wasm32"))]
            utils::save_native(shared_ui);
            ui.close();
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let str_save_as = &shared_ui.loc("top_bar.file.save_as");
            if top_bar_button!(str_save_as, Some(&config.keys.save_as)).clicked() {
                shared_ui.save_path = None;
                utils::save_native(shared_ui);
                ui.close();
            }
        }
        let str_export = &shared_ui.loc("top_bar.file.export");
        if top_bar_button!(str_export, Some(&config.keys.export)).clicked() {
            events.open_export_modal();
            ui.close();
        }
        #[cfg(not(target_arch = "wasm32"))]
        if shared_ui.sequence_opts.last_dest.is_some() {
            let str_again = &shared_ui.loc("top_bar.file.export_again");
            if top_bar_button!(str_again, Some(&export_modal::EXPORT_AGAIN)).clicked() {
                export_modal::export_again(shared_ui);
                ui.close();
            }
        }
        let str_startup = &shared_ui.loc("top_bar.file.startup");
        if top_bar_button!(str_startup, None).clicked() {
            shared_ui.first_startup = false;
            shared_ui.startup_window = true;
            ui.close();
        }
        // disabled: export video is unstable and not really necessary (focus on sprite export instead!)
        if false && top_bar_button!("Export Video", None).clicked() {
            // check if ffmpeg exists and complain if it doesn't
            let mut ffmpeg = false;
            match std::process::Command::new("ffmpeg")
                .arg("-version")
                .output()
            {
                Ok(output) => {
                    if output.status.success() {
                        ffmpeg = true;
                    } else {
                        println!("ffmpeg command ran but returned an error:");
                    }
                }
                Err(e) => {
                    println!("Failed to run ffmpeg: {}", e);
                    println!("Make sure ffmpeg is installed and in your $PATH.");
                }
            }
            if !ffmpeg {
                events.open_modal("startup.error_ffmpeg", false);
                return;
            }

            // complain if there's no proper animation to export
            let sel = selections.clone();
            if selections.anim == usize::MAX {
                let anims = &armature.animations;
                if anims.len() == 0 || anims[0].keyframes.len() == 0 {
                    events.open_modal("No animation available.", false);
                    return;
                } else {
                    //selections.anim = 0;
                }
            } else if armature.sel_anim(&sel).unwrap().keyframes.last() == None {
                events.open_modal("No animation available.", false);
                return;
            }

            //edit_mode.recording = true;
            //edit_mode.anim_open = true;
            //edit_mode.done_recording = true;
            events.select_anim_frame(0, false, false);
            ui.close();
        }
    });
}

fn menu_view_button(
    ui: &mut egui::Ui,
    config: &Config,
    shared_ui: &crate::Ui,
    events: &mut EventState,
    edit_mode: &EditMode,
) {
    let mut offset = 0.;

    let str_view = &shared_ui.loc("top_bar.view.heading");
    let title = egui::RichText::new(str_view).color(config.colors.text);
    ui.menu_button(title, |ui| {
        macro_rules! tpb {
            ($name:expr, $kb:expr) => {
                top_bar_button(ui, $name, $kb, &mut offset, &config, true, &shared_ui)
            };
        }

        ui.set_width(125.);
        let str_zoom_in = &shared_ui.loc("top_bar.view.zoom_in");
        if tpb!(str_zoom_in, Some(&config.keys.zoom_in_camera)).clicked() {
            events.cam_zoom_in();
        }
        let str_zoom_out = &shared_ui.loc("top_bar.view.zoom_out");
        if tpb!(str_zoom_out, Some(&config.keys.zoom_out_camera)).clicked() {
            events.cam_zoom_out();
        }
        let key = if edit_mode.show_cameras { "top_bar.view.hide_cameras" } else { "top_bar.view.show_cameras" };
        if tpb!(&shared_ui.loc(key), None).clicked() {
            events.toggle_show_cameras();
            ui.close();
        }
        if tpb!(&shared_ui.loc("top_bar.view.add_camera"), None).clicked() {
            events.add_camera();
            ui.close();
        }
        if tpb!(&shared_ui.loc("top_bar.view.face_rig"), None).clicked() {
            events.open_face_panel();
            ui.close();
        }
    });
}

fn menu_edit_button(
    ui: &mut egui::Ui,
    config: &Config,
    shared_ui: &crate::Ui,
    events: &mut EventState,
    copy_buffer: &CopyBuffer,
) {
    let mut offset = 0.;
    let str_edit = &shared_ui.loc("top_bar.edit.heading");
    let title = egui::RichText::new(str_edit).color(config.colors.text);
    ui.menu_button(title, |ui| {
        ui.set_width(90.);
        let str_undo = &shared_ui.loc("top_bar.edit.undo");
        let key_undo = Some(&config.keys.undo);
        #[rustfmt::skip]
        if top_bar_button(ui, str_undo, key_undo, &mut offset, &config, true, &shared_ui).clicked() {
            events.undo();
            ui.close();
        };
        let str_redo = &shared_ui.loc("top_bar.edit.redo");
        let key_redo = Some(&config.keys.redo);
        #[rustfmt::skip]
        if top_bar_button(ui, str_redo, key_redo, &mut offset, &config, true, &shared_ui).clicked() {
            events.redo();
            ui.close();
        };

        let str_copy = &shared_ui.loc("top_bar.edit.copy");
        let key_copy = Some(&config.keys.copy);
        let can_copy = shared_ui.last_selected != "";
        #[rustfmt::skip]
        let button = top_bar_button(ui, str_copy, key_copy, &mut offset, &config, can_copy, &shared_ui);
        if can_copy && button.clicked() {
            events.global_copy();
            ui.close();
        }

        let can_paste = copy_buffer.bones.len() > 0 || copy_buffer.keyframes.len() > 0;
        let str_paste = &shared_ui.loc("top_bar.edit.paste");
        let key_paste = Some(&config.keys.paste);
        #[rustfmt::skip]
        let button = top_bar_button(ui, str_paste, key_paste, &mut offset, &config, can_paste, &shared_ui);
        if can_paste && button.clicked() {
            events.global_paste();
            ui.close();
        }
    });
}

/// `Camera.zoom` of a new armature, shown as 100% by the Zoom tool.
const DEFAULT_ZOOM: f32 = 2000.;

/// Envelope tool: the selected mesh's bind index (and bone) on each bone's envelope,
/// behind the panels. Clicking one selects that bind (docs/ENVELOPES.md §4.1).
fn envelope_labels(context: &Context, shared_ui: &crate::Ui, config: &Config, events: &mut EventState) {
    let ppp = context.pixels_per_point();
    for label in &shared_ui.envelope_labels {
        let pos = egui::pos2(label.pos.x / ppp, label.pos.y / ppp);
        let id = egui::Id::new(("envelope_label", label.bind));
        egui::Area::new(id)
            .fixed_pos(pos)
            .pivot(egui::Align2::CENTER_CENTER)
            .order(egui::Order::Background)
            .show(context, |ui| {
                let fill = if label.selected { config.colors.light_accent } else { config.colors.dark_accent };
                let frame = egui::Frame::new()
                    .fill(fill.into())
                    .corner_radius(egui::CornerRadius::same(3))
                    .inner_margin(egui::Margin::symmetric(5, 1));
                let text = egui::RichText::new(&label.text).color(config.colors.text).size(12.);
                let response = frame
                    .show(ui, |ui| ui.add(egui::Label::new(text).selectable(false).sense(egui::Sense::click())))
                    .inner
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(shared_ui.loc("toolbar.envelope_label_desc"));
                if response.clicked() {
                    events.select_bind(label.bind as i32);
                }
            });
    }
}

/// `ToolIcon::Camera`'s index in `Ui::toolbar_icons`.
pub const CAMERA_ICON: usize = ToolIcon::Camera as usize;

/// Icons in `assets/toolbar_icons.png`, in strip order.
#[derive(Clone, Copy)]
enum ToolIcon {
    Move,
    Rotate,
    Scale,
    Pan,
    Zoom,
    Fit,
    Pen,
    Eraser,
    Trace,
    Center,
    Reset,
    Retriangulate,
    /// unused: the strip's snap cell
    #[allow(dead_code)]
    Snap,
    Envelope,
    PaintWeights,
    Camera,
    Extrude,
    MotionPath,
}

/// The canvas toolbar (docs/TOPOLOGY_TOOLS.md §2): tools on the left, the active
/// tool's options on the right. A panel, so it only spans the canvas when drawn
/// after the side panels.
fn toolbar(
    egui_ctx: &egui::Context,
    armature: &Armature,
    selections: &SelectionState,
    edit_mode: &EditMode,
    events: &mut EventState,
    camera: &Camera,
    shared_ui: &mut crate::Ui,
    config: &Config,
) {
    let bone = armature.sel_bone(&selections);
    // IK owns both this bone's rotation and position (docs/IK.md §4.2)
    let has_ik = bone.map_or(false, |bone| {
        let (rot, pos) = ik::locks(&armature.bones, bone.id);
        rot && pos
    });
    let has_tex = bone.map_or(false, |bone| armature.tex_of(bone.id) != None);
    let editing_mesh = edit_mode.editing_mesh && has_tex;

    let panel = egui::TopBottomPanel::top("toolbar").frame(egui::Frame {
        fill: config.colors.main.into(),
        stroke: Stroke::new(1., config.colors.dark_accent),
        inner_margin: egui::Margin::symmetric(6, 3),
        ..Default::default()
    });
    let panel = panel.show(egui_ctx, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 2.;
            macro_rules! sep {
                () => {
                    ui.add_space(4.);
                    ui.separator();
                    ui.add_space(4.);
                };
            }

            // transform tools
            type E = EditModes;
            let transform = edit_mode.tool == Tool::Transform;
            // a selected render camera is moved and resized with the Transform tool too
            let can_transform = (bone != None && !edit_mode.showing_mesh && !has_ik)
                || selections.camera.is_some();
            #[rustfmt::skip]
            let transforms = [
                (ToolIcon::Move, E::Move, "edit_bar.move.heading", config.keys.transform_move),
                (ToolIcon::Rotate, E::Rotate, "edit_bar.rotate.heading", config.keys.transform_rotate),
                (ToolIcon::Scale, E::Scale, "edit_bar.scale.heading", config.keys.transform_scale),
            ];
            for (icon, mode, name, key) in transforms {
                let selected = transform && edit_mode.current == mode;
                let hover = format!("{} ({})", shared_ui.loc(name), key.display());
                if tool_button(ui, shared_ui, config, icon, selected, can_transform, hover).clicked()
                {
                    match mode {
                        E::Move => events.edit_mode_move(),
                        E::Rotate => events.edit_mode_rotate(),
                        _ => events.edit_mode_scale(),
                    }
                }
            }
            // extrude: a child of the selected bone, ready to be moved into place
            let keys = &config.keys;
            let hover = format!(
                "{} ({})\n\n{}",
                shared_ui.loc("toolbar.extrude"),
                keys.extrude_bone.display(),
                shared_ui.loc("toolbar.extrude_desc")
            );
            if tool_button(ui, shared_ui, config, ToolIcon::Extrude, false, true, hover).clicked() {
                events.extrude_bone();
            }
            sep!();

            // navigation
            #[rustfmt::skip]
            let nav = [
                (ToolIcon::Pan, Tool::Pan, shared_ui.loc("toolbar.pan"), Some(keys.tool_pan)),
                (ToolIcon::Zoom, Tool::Zoom, shared_ui.loc("toolbar.zoom_desc"), None),
            ];
            for (icon, tool, name, key) in nav {
                let hover = match key {
                    Some(key) => format!("{} ({})", name, key.display()),
                    None => name,
                };
                let selected = edit_mode.tool == tool;
                if tool_button(ui, shared_ui, config, icon, selected, true, hover).clicked() {
                    events.set_tool(tool as usize);
                }
            }
            let fit = shared_ui.loc("toolbar.fit_desc");
            let hover = format!("{} ({})", fit, keys.fit_view.display());
            if tool_button(ui, shared_ui, config, ToolIcon::Fit, false, true, hover).clicked() {
                events.fit_view();
            }
            sep!();

            // topology tools, on the selected bone's mesh
            let mut hover = format!(
                "{} ({})\n\n{}",
                shared_ui.loc("toolbar.pen"),
                keys.tool_pen.display(),
                shared_ui.loc("toolbar.pen_desc")
            );
            if !has_tex {
                hover += &format!("\n\n{}", shared_ui.loc("toolbar.needs_texture"));
            }
            let selected = edit_mode.tool == Tool::Pen;
            if tool_button(ui, shared_ui, config, ToolIcon::Pen, selected, has_tex, hover).clicked() {
                events.set_tool(Tool::Pen as usize);
            }

            let mut hover = format!(
                "{} ({})\n\n{}",
                shared_ui.loc("toolbar.eraser"),
                keys.tool_eraser.display(),
                shared_ui.loc("toolbar.eraser_desc")
            );
            if !has_tex {
                hover += &format!("\n\n{}", shared_ui.loc("toolbar.needs_texture"));
            }
            let selected = edit_mode.tool == Tool::Eraser;
            if tool_button(ui, shared_ui, config, ToolIcon::Eraser, selected, has_tex, hover).clicked() {
                events.set_tool(Tool::Eraser as usize);
            }
            sep!();

            // skinning
            let hover = format!(
                "{} ({})\n\n{}",
                shared_ui.loc("toolbar.envelope"),
                keys.tool_envelope.display(),
                shared_ui.loc("toolbar.envelope_desc")
            );
            let selected = edit_mode.tool == Tool::Envelope;
            if tool_button(ui, shared_ui, config, ToolIcon::Envelope, selected, true, hover).clicked() {
                events.set_tool(Tool::Envelope as usize);
            }
            let hover = format!(
                "{} ({})\n\n{}",
                shared_ui.loc("toolbar.paint_weights"),
                keys.tool_paint_weights.display(),
                shared_ui.loc("toolbar.paint_weights_desc")
            );
            let selected = edit_mode.tool == Tool::PaintWeights;
            if tool_button(ui, shared_ui, config, ToolIcon::PaintWeights, selected, true, hover).clicked() {
                events.set_tool(Tool::PaintWeights as usize);
            }
            sep!();

            // motion paths (docs/MOTION_PATH.md §5): in Animation mode, on the selected bone
            let can_path = edit_mode.anim_open && bone.is_some() && selections.anim != usize::MAX;
            let mut hover = format!("{} ({})\n\n{}", shared_ui.loc("toolbar.motion_path"), keys.tool_motion_path.display(), shared_ui.loc("toolbar.motion_path_desc"));
            if !can_path {
                hover += &format!("\n\n{}", shared_ui.loc("toolbar.motion_path_needs"));
            }
            let selected = edit_mode.tool == Tool::MotionPath;
            if tool_button(ui, shared_ui, config, ToolIcon::MotionPath, selected, can_path, hover).clicked() {
                events.set_tool(if selected { Tool::Transform } else { Tool::MotionPath } as usize);
            }
            sep!();

            // render cameras (docs/FRAME_SEQUENCES.md §4.2): show them, or add the first
            let hover = format!("{}\n\n{}", shared_ui.loc("toolbar.cameras"), shared_ui.loc("toolbar.cameras_desc"));
            if tool_button(ui, shared_ui, config, ToolIcon::Camera, edit_mode.show_cameras, true, hover).clicked() {
                if armature.cameras.is_empty() {
                    events.add_camera();
                } else {
                    events.toggle_show_cameras();
                }
            }

            // mesh actions, while editing the selected bone's mesh
            if editing_mesh {
                sep!();
                let bone = bone.unwrap();
                let md = "bone_panel.mesh_deformation";
                let trace_desc = if shared_ui.tracing {
                    format!("{md}.trace_finish_desc")
                } else {
                    format!("{md}.trace_desc")
                };
                let trace = shared_ui.loc(&format!("{md}.trace"));
                let hover = format!("{}\n\n{}", trace, shared_ui.loc(&trace_desc));
                let tracing = shared_ui.tracing;
                if tool_button(ui, shared_ui, config, ToolIcon::Trace, tracing, true, hover).clicked()
                {
                    // Trace replaces the mesh and removes its binds, so ask first if there are any
                    if shared_ui.tracing {
                        shared_ui.tracing = false;
                    } else if !bone.binds.is_empty() {
                        shared_ui.tracing_detail = None;
                        shared_ui.tracing_padding = None;
                        shared_ui.tracing_density = None;
                        let str = shared_ui.loc("polar.trace_with_binds");
                        events.open_polar_modal(PolarId::TraceWithBinds, str);
                    } else {
                        shared_ui.tracing = true;
                        shared_ui.tracing_detail = None;
                        shared_ui.tracing_padding = None;
                        shared_ui.tracing_density = None;
                        events.trace_bone_verts();
                    }
                }

                macro_rules! action {
                    ($icon:expr, $name:expr, $desc:expr, $enabled:expr) => {{
                        let name = shared_ui.loc(&$name);
                        let hover = format!("{}\n\n{}", name, shared_ui.loc(&$desc));
                        tool_button(ui, shared_ui, config, $icon, false, $enabled, hover).clicked()
                    }};
                }
                let (center, center_desc) = (format!("{md}.center"), format!("{md}.center_desc"));
                if action!(ToolIcon::Center, center, center_desc, true) {
                    events.center_bone_verts();
                }
                let (reset, reset_desc) = (format!("{md}.reset"), format!("{md}.reset_desc"));
                let can_reset = selections.bind == -1;
                if action!(ToolIcon::Reset, reset, reset_desc, can_reset) {
                    events.reset_vertices();
                }
                let retri = "toolbar.retriangulate";
                if action!(ToolIcon::Retriangulate, retri, "toolbar.retriangulate_desc", true) {
                    let str = shared_ui.loc("polar.retriangulate");
                    events.open_polar_modal(PolarId::Retriangulate, str);
                }
            }

            // the active tool's options, right-aligned
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                tool_options(ui, edit_mode, has_ik, editing_mesh, events, camera, shared_ui, config);
            });
        });

        // weight painting's options don't fit beside the tools: a second row
        if edit_mode.tool == Tool::PaintWeights {
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                paint_options(ui, edit_mode, events, shared_ui, config, armature, selections);
            });
        }
    });
    shared_ui.toolbar_rect = Some(panel.response.rect);
}

/// Paint Weights options (docs/ENVELOPES.md §4.5), on their own toolbar row, left to
/// right: the bone being painted (one of the mesh's weight binds), the mode, radius,
/// strength and a hint. Too many to fit beside the tools.
fn paint_options(
    ui: &mut egui::Ui,
    edit_mode: &EditMode,
    events: &mut EventState,
    shared_ui: &mut crate::Ui,
    config: &Config,
    armature: &Armature,
    selections: &SelectionState,
) {
    let loc = |shared_ui: &crate::Ui, key: &str| shared_ui.loc(&format!("toolbar.paint.{key}"));
    let mut dim = config.colors.text;
    dim -= Color::new(50, 50, 50, 0);

    // the bones this mesh can be painted with: its weight binds
    let mesh = armature.sel_bone(selections).filter(|_| selections.bone_ids.len() == 1);
    let binds: Vec<(usize, String)> = mesh.map_or(vec![], |m| {
        (0..m.binds.len())
            .filter_map(|k| {
                let (bone, _) = skin::bind_shares(&armature.bones, m, k)?;
                let name = armature.bones.iter().find(|b| b.id == bone).map_or(String::new(), |b| b.name.clone());
                Some((k, format!("{k}  {name}")))
            })
            .collect()
    });
    if binds.is_empty() {
        ui.label(egui::RichText::new(loc(shared_ui, "needs_skin")).color(dim));
        return;
    }

    ui.label(loc(shared_ui, "bone")).on_hover_text(loc(shared_ui, "bone_desc"));
    let current = binds.iter().find(|(k, _)| *k as i32 == selections.bind).map_or(String::new(), |b| b.1.clone());
    egui::ComboBox::new("paint_bone", "").selected_text(current).show_ui(ui, |ui| {
        for (k, name) in &binds {
            if ui.selectable_label(*k as i32 == selections.bind, name).clicked() {
                events.select_bind(*k as i32);
            }
        }
    });
    ui.add_space(10.);

    use crate::weights::PaintMode;
    for (mode, key) in [(PaintMode::Add, "add"), (PaintMode::Subtract, "subtract"), (PaintMode::Smooth, "smooth")] {
        let desc = loc(shared_ui, &format!("{key}_desc"));
        if selection_button(loc(shared_ui, key), edit_mode.paint_mode == mode, ui).on_hover_text(desc).clicked() {
            events.set_paint_mode(mode as usize);
        }
    }
    ui.add_space(6.);
    let lasso_desc = loc(shared_ui, "lasso_desc");
    if selection_button(loc(shared_ui, "lasso"), edit_mode.paint_lasso, ui).on_hover_text(lasso_desc).clicked() {
        events.toggle_paint_lasso();
    }
    ui.add_space(10.);

    ui.label(loc(shared_ui, "radius")).on_hover_text(loc(shared_ui, "radius_desc"));
    let (edited, value, _) = ui.float_input("paint_radius".to_string(), shared_ui, edit_mode.paint_radius.round(), 1., None);
    if edited && value > 0. {
        events.set_paint_radius(value);
    }
    ui.add_space(10.);

    ui.label(loc(shared_ui, "strength")).on_hover_text(loc(shared_ui, "strength_desc"));
    let mut strength = edit_mode.paint_strength;
    let slider = egui::Slider::new(&mut strength, 0.0..=1.0).max_decimals(2);
    if ui.add_sized([140., 18.], slider).changed() {
        events.set_paint_strength(strength);
    }
    ui.add_space(10.);

    ui.label(egui::RichText::new(loc(shared_ui, "hint")).color(dim));
}

/// Laid out right to left, so items are added in reverse.
fn tool_options(
    ui: &mut egui::Ui,
    edit_mode: &EditMode,
    has_ik: bool,
    editing_mesh: bool,
    events: &mut EventState,
    camera: &Camera,
    shared_ui: &mut crate::Ui,
    config: &Config,
) {
    // weight painting has its own row (`toolbar`)
    if edit_mode.tool == Tool::PaintWeights {
        return;
    }

    // pen: snapping and angle lock, and how to finish
    if edit_mode.tool == Tool::Pen {
        let mut col = config.colors.text;
        col -= Color::new(50, 50, 50, 0);
        let hint = shared_ui.loc("toolbar.pen_hint");
        ui.label(egui::RichText::new(hint).color(col));
        ui.add_space(6.);
        let angle = shared_ui.loc("toolbar.pen_angle");
        let angle_desc = shared_ui.loc("toolbar.pen_angle_desc");
        if selection_button(angle, edit_mode.pen_angle_lock, ui).on_hover_text(angle_desc).clicked() {
            events.toggle_pen_angle_lock();
        }
        let snap = shared_ui.loc("toolbar.pen_snap");
        let snap_desc = shared_ui.loc("toolbar.pen_snap_desc");
        if selection_button(snap, !edit_mode.pen_no_snap, ui).on_hover_text(snap_desc).clicked() {
            events.toggle_pen_snap();
        }
        return;
    }

    // envelopes: which to show, and how to resize both ends
    if edit_mode.tool == Tool::Envelope {
        let mut col = config.colors.text;
        col -= Color::new(50, 50, 50, 0);
        let hint = shared_ui.loc("toolbar.envelope_hint");
        ui.label(egui::RichText::new(hint).color(col));
        ui.add_space(6.);
        let all = shared_ui.loc("toolbar.envelope_show_all");
        let all_desc = shared_ui.loc("toolbar.envelope_show_all_desc");
        if selection_button(all, edit_mode.show_all_envelopes, ui).on_hover_text(all_desc).clicked() {
            events.toggle_show_all_envelopes();
        }
        return;
    }

    // eraser mode; Ctrl swaps it for one stroke
    if edit_mode.tool == Tool::Eraser {
        let mut col = config.colors.text;
        col -= Color::new(50, 50, 50, 0);
        let hint = shared_ui.loc("toolbar.eraser_swap");
        ui.label(egui::RichText::new(hint).color(col));
        ui.add_space(6.);
        let delete = shared_ui.loc("toolbar.eraser_delete");
        let delete_desc = shared_ui.loc("toolbar.eraser_delete_desc");
        if selection_button(delete, edit_mode.eraser_delete, ui).on_hover_text(delete_desc).clicked() {
            events.set_eraser_delete(1);
        }
        let dissolve = shared_ui.loc("toolbar.eraser_dissolve");
        let dissolve_desc = shared_ui.loc("toolbar.eraser_dissolve_desc");
        if selection_button(dissolve, !edit_mode.eraser_delete, ui).on_hover_text(dissolve_desc).clicked() {
            events.set_eraser_delete(0);
        }
        return;
    }

    // zoom level: 100% is the default zoom of a new armature
    if edit_mode.tool == Tool::Zoom {
        let percent = DEFAULT_ZOOM / camera.zoom * 100.;
        let (edited, value, _) =
            ui.float_input("zoom_percent".to_string(), shared_ui, percent.round(), 1., None);
        if edited && value > 0. {
            events.edit_camera(camera.pos.x, camera.pos.y, DEFAULT_ZOOM * 100. / value);
        }
        ui.label("%");
        return;
    }

    // tracing parameters (moved from the bone panel)
    if editing_mesh && shared_ui.tracing {
        // right-to-left: the last option drawn is leftmost
        let md = "bone_panel.mesh_deformation";
        macro_rules! option {
            ($id:expr, $value:expr, $key:expr) => {{
                let (edited, value, _) = ui.float_input($id.to_string(), shared_ui, $value, 1., None);
                ui.label(shared_ui.loc(&format!("{md}.{}", $key)))
                    .on_hover_text(shared_ui.loc(&format!("{md}.{}_desc", $key)));
                ui.add_space(8.);
                edited.then_some(value)
            }};
        }
        let alpha = shared_ui.tracing_alpha as f32;
        if let Some(v) = option!("trace_alpha", alpha, "trace_alpha") {
            shared_ui.tracing_alpha = v.clamp(1., 255.) as u8;
            events.trace_bone_verts();
        }
        // outline-only has no interior, so no density
        if !shared_ui.tracing_outline_only {
            let density = shared_ui.tracing_density.unwrap_or(0.);
            if let Some(v) = option!("trace_density", density, "trace_density") {
                shared_ui.tracing_density = Some(v.max(0.));
                events.trace_bone_verts();
            }
        }
        let padding = shared_ui.tracing_padding.unwrap_or(0.);
        if let Some(v) = option!("trace_padding", padding, "padding") {
            shared_ui.tracing_padding = Some(v.max(0.));
            events.trace_bone_verts();
        }
        let detail = shared_ui.tracing_detail.unwrap_or(0.);
        if let Some(v) = option!("trace_detail", detail, "trace_detail") {
            shared_ui.tracing_detail = Some(v.max(0.));
            events.trace_bone_verts();
        }
        let mut outline = shared_ui.tracing_outline_only;
        let desc = shared_ui.loc(&format!("{md}.trace_outline_desc"));
        let str_outline = shared_ui.loc(&format!("{md}.trace_outline"));
        if ui.checkbox(&mut outline, str_outline).on_hover_text(desc).changed() {
            shared_ui.tracing_outline_only = outline;
            events.trace_bone_verts();
        }
        ui.add_space(8.);
        return;
    }

    // snapping hints while dragging a transform (the shortcuts do nothing on IK bones)
    if edit_mode.tool != Tool::Transform || has_ik {
        return;
    }
    if edit_mode.is_moving || edit_mode.is_rotating || edit_mode.is_scaling {
        shared_ui.cursor_icon = egui::CursorIcon::Crosshair;
    }
    macro_rules! edit_feature {
        ($str:expr, $key:expr, $pressed:expr) => {
            let col = if $pressed {
                let mut col = config.colors.light_accent;
                col -= Color::new(10, 10, 10, 0);
                col
            } else {
                config.colors.dark_accent
            };
            let frame = egui::Frame::new().fill(col.into());
            frame.inner_margin(egui::Margin::symmetric(4, 1)).show(ui, |ui| {
                ui.label(format!("{}  {}", $str, $key.display()));
            });
        };
    }
    if edit_mode.is_moving {
        let str = shared_ui.loc("edit_bar.move.snap");
        edit_feature!(str, config.keys.edit_snap, edit_mode.holding_edit_snap);
    } else if edit_mode.is_rotating {
        let loc = shared_ui.loc("edit_bar.rotate.snap");
        let str = format!("{} {}°", loc, config.rot_snap_step);
        edit_feature!(str, config.keys.edit_snap, edit_mode.holding_edit_snap);
    } else if edit_mode.is_scaling {
        let str = shared_ui.loc("edit_bar.scale.ratio");
        edit_feature!(str, config.keys.edit_modifier, edit_mode.holding_edit_mod);
        let str = shared_ui.loc("edit_bar.scale.snap");
        edit_feature!(str, config.keys.edit_snap, edit_mode.holding_edit_snap);
    }
}

fn tool_button(
    ui: &mut egui::Ui,
    shared_ui: &crate::Ui,
    config: &Config,
    icon: ToolIcon,
    selected: bool,
    enabled: bool,
    hover: String,
) -> egui::Response {
    let Some(tex) = shared_ui.toolbar_icons.get(icon as usize) else {
        return ui.label("?");
    };
    let image = egui::Image::new(tex)
        .fit_to_exact_size(egui::vec2(18., 18.))
        .tint(config.colors.text);
    let mut fill = Color32::TRANSPARENT;
    if selected {
        fill = ui.visuals().widgets.active.weak_bg_fill + Color32::from_rgb(20, 20, 20);
    }
    let button = egui::Button::image(image)
        .fill(fill)
        .min_size(egui::vec2(26., 24.))
        .corner_radius(egui::CornerRadius::same(3));
    let response = ui.add_enabled(enabled, button);
    let cursor = if selected {
        egui::CursorIcon::Default
    } else {
        egui::CursorIcon::PointingHand
    };
    response
        .on_hover_text(&hover)
        .on_disabled_hover_text(&hover)
        .on_hover_cursor(cursor)
}

fn bone_pivot_bar(
    egui_ctx: &egui::Context,
    armature: &Armature,
    selections: &SelectionState,
    edit_mode: &EditMode,
    events: &mut EventState,
    shared_ui: &mut crate::Ui,
    config: &Config,
) {
    let bone = armature.sel_bone(&selections).unwrap();

    if bone.tex == "" {
        return;
    }

    // edit mode window
    #[rustfmt::skip]
    let window = egui::Window::new("BonePivot").resizable(false).title_bar(false).max_width(100.).movable(false)
        .current_pos(egui::Pos2::new(
            shared_ui.edit_bar.pos.x + 7.5,
            shared_ui.edit_bar.pos.y + 6.,
        ));
    window.show(egui_ctx, |ui| {
        ui.horizontal(|ui| {
            macro_rules! edit_mode_button {
                ($label:expr, $check:expr, $key:expr) => {
                    ui.add_enabled_ui(bone.tex != "", |ui| {
                        let mut str = egui::text::LayoutJob::default();
                        ui::job_text(&format!("{} ", $label), None, &mut str);
                        let mut col = config.colors.text;
                        col -= Color::new(50, 50, 50, 0);
                        ui::job_text(&$key, Some(col.into()), &mut str);
                        if selection_button(str, $check, ui).clicked() {
                            events.toggle_editing_pivot()
                        };
                    })
                };
            }

            edit_mode_button!("Bone", !edit_mode.editing_pivot, "");
            edit_mode_button!("Pivot", edit_mode.editing_pivot, "");

            let mut col = config.colors.text;
            col -= Color::new(50, 50, 50, 0);
            let str = format!("{}", config.keys.toggle_edit_pivot.display());
            ui.label(egui::RichText::new(str).color(col));
        });
        // the Right layout places this bar by its width
        shared_ui.edit_bar.scale = ui.min_rect().size().into();
    });
}

fn animate_bar(
    egui_ctx: &Context,
    shared_ui: &mut crate::Ui,
    edit_mode: &EditMode,
    events: &mut EventState,
) {
    let window = egui::Window::new("Animating")
        .resizable(false)
        .title_bar(false)
        .max_width(100.)
        .movable(false)
        .current_pos(egui::Pos2::new(
            shared_ui.anim_bar.pos.x,
            shared_ui.anim_bar.pos.y,
        ));
    window.show(egui_ctx, |ui| {
        ui.horizontal(|ui| {
            // three modes: Armature (edit the rest pose), Pose (test-pose, see bind_pose.rs),
            // Animation
            let posing = edit_mode.pose_mode;
            let str_armature = &shared_ui.loc("armature_panel.heading");
            let armature_mode = !edit_mode.anim_open && !posing;
            if selection_button(str_armature, armature_mode, ui).clicked() {
                if posing {
                    events.toggle_pose_mode();
                }
                events.toggle_anim_panel_open(0);
            }
            let str_pose = shared_ui.loc("edit_bar.pose.heading");
            let pose_mode = !edit_mode.anim_open && posing;
            let pose = selection_button(str_pose, pose_mode, ui)
                .on_hover_text(shared_ui.loc("edit_bar.pose.desc"));
            if pose.clicked() && !posing {
                events.toggle_anim_panel_open(0);
                events.toggle_pose_mode();
            }
            let str_animation = &shared_ui.loc("keyframe_editor.heading");
            if selection_button(str_animation, edit_mode.anim_open, ui).clicked() {
                if posing {
                    events.toggle_pose_mode();
                }
                events.toggle_anim_panel_open(1);
            }
            shared_ui.anim_bar.scale = ui.min_rect().size().into();
        });
        shared_ui.anim_bar.scale = ui.min_rect().size().into();
    });
}

fn render_bar(
    egui_ctx: &Context,
    config: &Config,
    shared_ui: &mut crate::Ui,
    events: &mut EventState,
    armature: &Armature,
) {
    // check which toggles are eligible, and return if none are
    let mut eligibles = vec![false, false, false, false, false];
    for bone in &armature.bones {
        eligibles[1] = true;
        if armature.tex_of(bone.id) != None {
            eligibles[0] = true;
            if bone.verts_edited {
                eligibles[3] = true
            } else if !bone.verts_edited {
                eligibles[4] = true
            }
        }
        if bone.parent_id != -1 {
            eligibles[2] = true;
        }
    }
    if !eligibles.contains(&true) {
        return;
    }

    let margin = 6.;
    let window = egui::Window::new("Render")
        .resizable(false)
        .title_bar(false)
        .movable(false)
        .frame(egui::Frame {
            fill: config.colors.gradient.into(),
            inner_margin: margin.into(),
            stroke: Stroke {
                width: 1.,
                color: config.colors.dark_accent.into(),
            },
            ..Default::default()
        })
        .current_pos(egui::Pos2::new(
            shared_ui.render_bar.pos.x,
            shared_ui.render_bar.pos.y,
        ));
    window.show(egui_ctx, |ui| {
        let mut hovered = false;
        let mut idx = -1;

        if shared_ui.render_bar.expanded {
            ui.set_width(101.);
            //ui.set_height(122.);
        }

        macro_rules! button {
            ($field:expr, $str:expr, $icon:expr) => {
                idx += 1;
                if eligibles[idx as usize] {
                    let mut bg_col = config.colors.light_accent;
                    if !$field {
                        bg_col -= Color::new(20, 20, 20, 0);
                    }
                    let size;
                    let margin;
                    let font_size;
                    #[rustfmt::skip]
                    let str = if shared_ui.render_bar.prev_expanded {
                        size = [90., 20.];
                        font_size = 14;
                        margin = egui::Margin { top: 3, bottom: 3, right: 5, left: 6 };
                        format!("{} {}", $icon, $str)
                    } else {
                        size = [8., 20.];
                        font_size = 8;
                        margin = egui::Margin { top: 3, bottom: 3, right: 5, left: 6 };
                        $icon.to_string()
                    };
                    let cursor = egui::CursorIcon::PointingHand;
                    let mut col = if $field { config.colors.light_accent } else { config.colors.dark_accent };
                    if shared_ui.hovering_render_toggle == idx {
                        col += Color::new(25, 25, 25, 0);
                    }

                    let rect = egui::Rect::from_min_size(egui::Pos2::new(ui.cursor().left(), ui.cursor().top()), egui::Vec2::new(size[0], 21.));
                    let button = ui.interact(rect, $str.into(), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                    egui::Frame::new()
                        .inner_margin(margin)
                        .fill(col.into())
                        .show(ui, |ui| {
                            ui.set_width(size[0]);
                            ui.scope(|ui| {
                                ui.style_mut().interaction.selectable_labels = false;
                                ui.label(egui::RichText::new(str).size(font_size as f32));
                            });
                        })
                        .response;
                    if button.hovered() || button.has_focus() {
                        shared_ui.hovering_render_toggle = idx;
                        hovered = true;
                        shared_ui.render_bar.expanded = true;
                    }
                    if button.on_hover_cursor(cursor).clicked() {
                        $field = !$field;
                        events.update_render_options();
                    }
                }
            };
        }

        button!(shared_ui.render_textures, "Textures", "🖻");
        button!(shared_ui.render_points, "Points", "⏺");
        button!(shared_ui.render_kites, "Kites", "♦");
        button!(shared_ui.render_mesh_wf, "Mesh Wires", "⬟");
        button!(shared_ui.render_rects, "Rects", "⬛");

        shared_ui.render_bar.prev_expanded = shared_ui.render_bar.expanded;
        if !hovered {
            shared_ui.hovering_render_toggle = -1;
            shared_ui.render_bar.expanded = ui.ui_contains_pointer();
        }
        shared_ui.render_bar.scale = ui.min_rect().size().into();
    });
}

fn camera_bar(
    egui_ctx: &Context,
    config: &Config,
    shared_ui: &mut crate::Ui,
    camera: &Camera,
    events: &mut EventState,
) {
    let margin = 6.;
    let mut hovered = false;
    let window = egui::Window::new("Camera")
        .resizable(false)
        .title_bar(false)
        .max_width(60.)
        .max_height(25.)
        .movable(false)
        .frame(egui::Frame {
            fill: config.colors.gradient.into(),
            inner_margin: margin.into(),
            stroke: Stroke {
                width: 1.,
                color: config.colors.dark_accent.into(),
            },
            ..Default::default()
        })
        .current_pos(egui::Pos2::new(
            shared_ui.camera_bar.pos.x,
            shared_ui.camera_bar.pos.y,
        ));
    window.show(egui_ctx, |ui| {
        // invisible focus element, for expansion via Tab
        let focus_id = ui.make_persistent_id("camera_bar_focus");
        let rect = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(0.0, 0.0));
        let focus_response = ui.interact(rect, focus_id, egui::Sense::focusable_noninteractive());
        if focus_response.has_focus() {
            shared_ui.camera_bar.expanded = true;
            hovered = true;
        }

        if !shared_ui.camera_bar.expanded {
            ui.scope(|ui| {
                ui.style_mut().interaction.selectable_labels = false;
                ui.label(egui::RichText::new("🎥").size(16.));
            });
        } else {
            ui.set_width(60.);
            ui.set_height(66.);

            // show inputs on 2nd frame of being expanded, to prevent visible layout jittering
            if shared_ui.camera_bar.prev_expanded {
                macro_rules! input {
                    ($float:expr, $id:expr, $label:expr, $tip:expr) => {
                        ui.horizontal(|ui| {
                            ui.label($label).on_hover_text(&shared_ui.loc($tip));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let id = $id.to_string();
                                let (edited, value, input) =
                                    ui.float_input(id, shared_ui, $float.round(), 1., None);
                                if input.has_focus() {
                                    hovered = true;
                                    shared_ui.camera_bar.expanded = true;
                                }
                                if edited {
                                    let cam = &camera;
                                    if $id.to_string() == "cam_pos_x" {
                                        events.edit_camera(value, cam.pos.y, cam.zoom);
                                    } else if $id.to_string() == "cam_pos_y" {
                                        events.edit_camera(cam.pos.x, value, cam.zoom);
                                    } else if $id.to_string() == "cam_zoom" {
                                        events.edit_camera(cam.pos.x, cam.pos.y, value);
                                    }
                                }
                            })
                        })
                    };
                }

                input!(camera.pos.x, "cam_pos_x", "X", "cam_x");
                input!(camera.pos.y, "cam_pos_y", "Y", "cam_y");
                input!(camera.zoom, "cam_zoom", "🔍", "cam_zoom");
            }
        }

        shared_ui.camera_bar.prev_expanded = shared_ui.camera_bar.expanded;
        shared_ui.camera_bar.expanded = hovered || ui.ui_contains_pointer();
        shared_ui.camera_bar.scale = ui.min_rect().size().into();
    });
}

/// Default styling to apply across all UI.
pub fn default_styling(context: &Context, config: &Config) {
    let mut visuals = egui::Visuals::dark();
    let colors = &config.colors;

    visuals.menu_corner_radius = egui::CornerRadius::ZERO;

    // remove rounded corners on windows
    visuals.window_corner_radius = egui::CornerRadius::ZERO;

    visuals.widgets.inactive.corner_radius = egui::CornerRadius::ZERO;
    visuals.widgets.inactive.weak_bg_fill = colors.light_accent.into();
    visuals.widgets.inactive.bg_fill = colors.dark_accent.into();

    visuals.widgets.hovered.corner_radius = egui::CornerRadius::ZERO;
    visuals.widgets.hovered.weak_bg_fill = colors.light_accent.into();
    visuals.widgets.hovered.bg_fill = colors.dark_accent.into();

    visuals.widgets.active.corner_radius = egui::CornerRadius::ZERO;
    visuals.widgets.active.weak_bg_fill = colors.light_accent.into();
    visuals.widgets.active.bg_fill = colors.dark_accent.into();

    visuals.widgets.open.corner_radius = egui::CornerRadius::ZERO;
    visuals.widgets.open.weak_bg_fill = colors.dark_accent.into();
    visuals.widgets.open.bg_fill = colors.dark_accent.into();
    visuals.widgets.open.bg_stroke = egui::Stroke::new(1., colors.dark_accent);
    visuals.widgets.open.fg_stroke = egui::Stroke::new(1., colors.dark_accent);

    visuals.window_shadow = Shadow::NONE;
    visuals.window_fill = colors.main.into();
    visuals.panel_fill = colors.main.into();
    visuals.window_stroke = egui::Stroke::new(1., colors.dark_accent);

    visuals.widgets.noninteractive.bg_fill = colors.text.into();
    visuals.widgets.noninteractive.weak_bg_fill = colors.text.into();
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1., colors.text);
    visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::ZERO;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1., colors.dark_accent);

    visuals.selection.bg_fill = colors.light_accent.into();
    visuals.selection.stroke = egui::Stroke::new(1., colors.text);

    //visuals.override_text_color = Some(colors.text.into());
    //let mut col = colors.text;
    //col -= Color::new(100, 100, 100, 0);
    //visuals.weak_text_color = Some(col.into());

    visuals.hyperlink_color = colors.link.into();

    context.set_visuals(visuals);
}

pub fn selection_button(
    text: impl Into<egui::WidgetText>,
    selected: bool,
    ui: &mut egui::Ui,
) -> egui::Response {
    let mut cursor = egui::CursorIcon::PointingHand;
    let mut bg_col = ui.visuals().widgets.active.weak_bg_fill;

    if selected {
        cursor = egui::CursorIcon::Default;
        bg_col = bg_col + egui::Color32::from_rgb(20, 20, 20);
    }

    let button = egui::Button::new(text)
        .fill(bg_col)
        .corner_radius(egui::CornerRadius::ZERO);

    ui.add(button).on_hover_cursor(cursor)
}

pub fn job_text(str: &str, color: Option<Color32>, job: &mut egui::text::LayoutJob) {
    let mut format = egui::TextFormat::default();
    if color != None {
        format.color = color.unwrap();
    }
    job.append(&str.to_string(), 0.0, format)
}

pub fn top_bar_button(
    ui: &mut egui::Ui,
    text: &str,
    key: Option<&egui::KeyboardShortcut>,
    offset: &mut f32,
    config: &Config,
    enabled: bool,
    shared_ui: &crate::Ui,
) -> egui::Response {
    let height = 20.;

    let rect = egui::Rect::from_min_size(
        egui::Pos2::new(ui.min_rect().left(), ui.min_rect().top() + *offset),
        egui::Vec2::new(ui.min_rect().width(), height),
    );

    // give appropriate sense to allow/prevent button from being tab-focused
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::empty()
    };

    let response: egui::Response = ui.allocate_rect(rect, sense);
    let painter = ui.painter_at(ui.min_rect());

    let col = if (response.hovered() || response.has_focus()) && enabled {
        config.colors.light_accent.into()
    } else {
        egui::Color32::TRANSPARENT
    };
    painter.rect_filled(rect, egui::CornerRadius::ZERO, col);

    // text
    let pos =
        egui::Pos2::new(ui.min_rect().left(), ui.min_rect().top() + *offset) + egui::vec2(5., 2.);
    let mut text_col = config.colors.text;
    if !enabled {
        text_col -= Color::new(60, 60, 60, 0);
    }
    let font = egui::FontId::new(13., egui::FontFamily::Proportional);
    painter.text(
        pos,
        egui::Align2::LEFT_TOP,
        text,
        font.clone(),
        text_col.into(),
    );

    let key_str = if key != None {
        key.unwrap().display()
    } else {
        "".to_string()
    };

    // kb key text
    if !shared_ui.mobile {
        let pos = egui::Pos2::new(ui.min_rect().right(), ui.min_rect().top() + *offset)
            + egui::vec2(-5., 2.5);
        let align = egui::Align2::RIGHT_TOP;
        painter.text(pos, align, key_str, font.clone(), egui::Color32::DARK_GRAY);
    }

    // set next button's Y to below this one
    *offset += height + 2.;

    response
}

#[derive(PartialEq, Clone)]
pub struct TextInputOptions {
    pub size: Vec2,
    pub focus: bool,
    pub placeholder: String,
    pub default: String,
    pub drag_modifier: f32, // 0 - disabled
}

impl Default for TextInputOptions {
    fn default() -> Self {
        TextInputOptions {
            size: Vec2::new(0., 0.),
            focus: false,
            placeholder: "".to_string(),
            default: "".to_string(),
            drag_modifier: 0.,
        }
    }
}

fn open_mobile_input(_value: String) {
    #[cfg(target_arch = "wasm32")]
    {
        crate::setEditInput(_value);
        crate::toggleElement(true, "edit-input-modal".to_string());
        crate::focusEditInput();
    }
}

// Wrapper for resizable panels.
// Handles toggling on_ui if resizing the panel itself.
pub fn draw_resizable_panel<T>(
    id: &str,
    panel: egui::InnerResponse<T>,
    events: &mut EventState,
    context: &egui::Context,
    camera: &Camera,
) {
    if let Some(resize) = context.read_response(egui::Id::new(id).with("__resize")) {
        if resize.hovered() || panel.response.hovered() {
            if !camera.on_ui {
                events.toggle_pointer_on_ui(true);
            }
        }
    }
}

pub fn load_png(
    handle: &mut Option<egui::TextureHandle>,
    bytes: &[u8],
    id: &str,
    context: &Context,
) {
    if *handle != None {
        return;
    }
    let img = image::load_from_memory(bytes).unwrap();
    let egui_img = egui::ColorImage::from_rgba_unmultiplied(
        [img.width() as usize, img.height() as usize],
        &img.into_rgba8(),
    );
    *handle = Some(context.load_texture(id, egui_img, Default::default()))
}

pub fn keyboard_shortcut(ui: &mut egui::Ui, label: String, key: egui::KeyboardShortcut) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(key.display());
        });
    });
}

pub fn empty_armature_starters(shared_ui: &mut crate::Ui, config: &Config, ui: &mut egui::Ui) {
    ui.label(shared_ui.loc("armature_panel.empty_armature"));
    ui.add_space(5.);
    let str_user_docs = shared_ui.loc("startup.resources.user_docs");
    let str = egui::RichText::new(str_user_docs).color(config.colors.link);
    if ui.clickable_label(str).clicked() {
        utils::open_docs("");
    }
    ui.add_space(5.);
    let str_guide = shared_ui.loc("startup.resources.starter_guide");
    let str = egui::RichText::new(str_guide).color(config.colors.link);
    if ui.clickable_label(str).clicked() {
        utils::open_docs("guide/starter-guide");
    }
}
