use crate::ui::WallmodView;
use gpui::prelude::*;
use gpui::*;
use gpui_component::button::*;
use gpui_component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_component::scroll::ScrollableElement;
use gpui_component::{h_flex, v_flex, ActiveTheme, Disableable, Selectable, Sizable, StyledExt};

pub fn render(
    view: &mut WallmodView,
    window: &mut Window,
    cx: &mut Context<WallmodView>,
) -> impl IntoElement {
    let _split_ratio = view.app.split_diff_ratio;
    let _base_path = view.app.base_image_path.clone();
    let preview_path = view.app.preview_path.clone();
    let is_loading = matches!(view.app.state, crate::app::AppState::Loading(_, _));
    let _hist_data = view.app.histogram_data.clone();
    let _img_name = view.app.image_filename.clone();
    let _img_w = view.app.image_width;
    let _img_h = view.app.image_height;
    let _wcag = view.app.wcag_contrast;
    let _current_theme = view.app.current_theme.clone();
    let _workspace_view = view.app.workspace_view;

    let chain = view.app.theme_chain.clone();
    let chaining_mode = view.app.chaining_mode;
    let global_bd = view.app.global_bit_depth;
    let auto_apply = view.app.auto_apply_nodes;

    v_flex().size_full().gap_6().p_6().overflow_y_scrollbar()
                                .child(
                                    h_flex().justify_between().items_center().w_full().p_4().border_1().border_color(cx.theme().border).rounded_xl().bg(cx.theme().secondary)
                                        .child(
                                            v_flex().gap_1()
                                                .child(div().text_lg().font_bold().child("Node-Based Theme Visualization"))
                                                .child(div().text_sm().text_color(cx.theme().muted_foreground).child(
                                                    if chaining_mode { "Chaining Mode Active: Themes and effects are applied sequentially." }
                                                    else { "Explore Mode Active: Single theme exploration on original image." }
                                                ))
                                        )
                                        .child(
                                            h_flex().gap_2().flex_wrap()
                                                .child(Button::new("btn_apply_pipeline").disabled(is_loading).child(gpui::svg().path("check.svg").size_4().text_color(cx.theme().primary)).tooltip("▶ Apply Pipeline").small().primary().cursor_pointer().on_click(cx.listener(|this, _, _, cx| {
                                                    this.trigger_async_processing(cx, "Applying node pipeline...");
                                                })))
                                                .child(Button::new("btn_toggle_auto_apply").disabled(is_loading).label(if auto_apply { "⚡ Auto-Apply: ON" } else { "⚡ Auto-Apply: OFF" }).small().outline().selected(auto_apply).cursor_pointer().on_click(cx.listener(|this, _, _, cx| {
                                                    this.app.auto_apply_nodes = !this.app.auto_apply_nodes;
                                                    if this.app.auto_apply_nodes {
                                                        this.trigger_async_processing(cx, "Auto-apply enabled, rendering pipeline...");
                                                    } else {
                                                        cx.notify();
                                                    }
                                                })))
                                                .child(Button::new("btn_pipe_mode").disabled(is_loading).child(gpui::svg().path("replace.svg").size_4().text_color(cx.theme().primary)).label(if chaining_mode { "Switch to Explore Mode" } else { "Switch to Chaining Mode" }).small().outline().cursor_pointer().on_click(cx.listener(|this, _, _, cx| {
                                                    this.app.chaining_mode = !this.app.chaining_mode;
                                                    cx.notify();
                                                })))
                                                .child(Button::new("btn_toggle_tracker").disabled(is_loading).label(if view.app.show_progress_panel { "Tracker: ON" } else { "Tracker: OFF" }).small().outline().selected(view.app.show_progress_panel).cursor_pointer().on_click(cx.listener(|this, _, _, cx| {
                                                    this.app.show_progress_panel = !this.app.show_progress_panel;
                                                    cx.notify();
                                                })))
                                                .child(Button::new("btn_pipe_clear").disabled(is_loading).child(gpui::svg().path("close.svg").size_4().text_color(gpui::Rgba { r: 0.9, g: 0.2, b: 0.2, a: 1.0 })).tooltip("Reset Chain").small().outline().cursor_pointer().on_click(cx.listener(|this, _, _, cx| {
                                                    let init = crate::app::state::ThemeSource::Preset("Default".to_string());
                                                    this.app.theme_chain = vec![crate::app::state::ThemeChainNode { id: 1, op: crate::app::state::PipelineOp::Theme(init.clone(), 1.0), theme: init.clone(), enabled: true, bit_depth: backend::types::BitDepthStyle::Bit32 }];
                                                    this.app.current_theme = init;
                                                    this.app.selected_preset = Some("Default".to_string());
                                                    this.trigger_node_processing(cx, "Resetting chain...");
                                                })))
                                        )
                                )
                                .child(
                                    v_flex().gap_3().w_full().p_4().border_1().border_color(cx.theme().border).rounded_xl().bg(cx.theme().background)
                                        .child(div().text_xs().font_bold().text_color(cx.theme().muted_foreground).child("PIPELINE ACTIONS & REUSABILITY (SINGLE & BATCH PROCESSING)"))
                                        .child(
                                            div().flex().flex_wrap().gap_2().w_full()
                                                .child(Button::new("btn_add_theme").disabled(is_loading).child("+ Theme Grade").small().primary().cursor_pointer().on_click(cx.listener(|this, _, _, cx| {
                                                    let next_id = this.app.theme_chain.iter().map(|n| n.id).max().unwrap_or(0) + 1;
                                                    let theme = this.app.current_theme.clone();
                                                    this.app.theme_chain.push(crate::app::state::ThemeChainNode {
                                                        id: next_id,
                                                        op: crate::app::state::PipelineOp::Theme(theme.clone(), 1.0),
                                                        theme,
                                                        enabled: true,
                                                        bit_depth: this.app.global_bit_depth,
                                                    });
                                                    this.app.chaining_mode = true;
                                                    this.trigger_node_processing(cx, "Added Theme Grade step...");
                                                })))
                                                .child(Button::new("btn_add_blur").disabled(is_loading).child("+ Blur Step").small().outline().cursor_pointer().on_click(cx.listener(|this, _, _, cx| {
                                                    let next_id = this.app.theme_chain.iter().map(|n| n.id).max().unwrap_or(0) + 1;
                                                    let theme = this.app.current_theme.clone();
                                                    this.app.theme_chain.push(crate::app::state::ThemeChainNode {
                                                        id: next_id,
                                                        op: crate::app::state::PipelineOp::Blur(10.0),
                                                        theme,
                                                        enabled: true,
                                                        bit_depth: this.app.global_bit_depth,
                                                    });
                                                    this.app.chaining_mode = true;
                                                    this.trigger_node_processing(cx, "Added Blur step...");
                                                })))
                                                .child(Button::new("btn_add_ps").disabled(is_loading).child("+ Color Adjust").small().outline().cursor_pointer().on_click(cx.listener(|this, _, _, cx| {
                                                    let next_id = this.app.theme_chain.iter().map(|n| n.id).max().unwrap_or(0) + 1;
                                                    let theme = this.app.current_theme.clone();
                                                    this.app.theme_chain.push(crate::app::state::ThemeChainNode {
                                                        id: next_id,
                                                        op: crate::app::state::PipelineOp::Photoshop(crate::modules::photoshop::PhotoshopParams {
                                                            brightness: 10,
                                                            contrast: 10.0,
                                                            saturation: 0.2,
                                                            hue: 0,
                                                        }),
                                                        theme,
                                                        enabled: true,
                                                        bit_depth: this.app.global_bit_depth,
                                                    });
                                                    this.app.chaining_mode = true;
                                                    this.trigger_node_processing(cx, "Added Color Adjust step...");
                                                })))
                                                .child(Button::new("btn_add_dither").disabled(is_loading).child("+ Dither").small().outline().cursor_pointer().on_click(cx.listener(|this, _, _, cx| {
                                                    let next_id = this.app.theme_chain.iter().map(|n| n.id).max().unwrap_or(0) + 1;
                                                    let theme = this.app.current_theme.clone();
                                                    this.app.theme_chain.push(crate::app::state::ThemeChainNode {
                                                        id: next_id,
                                                        op: crate::app::state::PipelineOp::Dither,
                                                        theme,
                                                        enabled: true,
                                                        bit_depth: this.app.global_bit_depth,
                                                    });
                                                    this.app.chaining_mode = true;
                                                    this.trigger_node_processing(cx, "Added Dithering step...");
                                                })))
                                                .child(Button::new("btn_add_sort").disabled(is_loading).child("+ Pixel Sort").small().outline().cursor_pointer().on_click(cx.listener(|this, _, _, cx| {
                                                    let next_id = this.app.theme_chain.iter().map(|n| n.id).max().unwrap_or(0) + 1;
                                                    let theme = this.app.current_theme.clone();
                                                    this.app.theme_chain.push(crate::app::state::ThemeChainNode {
                                                        id: next_id,
                                                        op: crate::app::state::PipelineOp::PixelSort,
                                                        theme,
                                                        enabled: true,
                                                        bit_depth: this.app.global_bit_depth,
                                                    });
                                                    this.app.chaining_mode = true;
                                                    this.trigger_node_processing(cx, "Added Pixel Sort step...");
                                                })))
                                                .child(Button::new("btn_add_gowall").disabled(is_loading).child("+ Gowall (Invert)").small().outline().cursor_pointer().on_click(cx.listener(|this, _, _, cx| {
                                                    let next_id = this.app.theme_chain.iter().map(|n| n.id).max().unwrap_or(0) + 1;
                                                    let theme = this.app.current_theme.clone();
                                                    this.app.theme_chain.push(crate::app::state::ThemeChainNode {
                                                        id: next_id,
                                                        op: crate::app::state::PipelineOp::Gowall(crate::app::gowall_state::GowallTool::Effects, "invert".to_string()),
                                                        theme,
                                                        enabled: true,
                                                        bit_depth: this.app.global_bit_depth,
                                                    });
                                                    this.app.chaining_mode = true;
                                                    this.trigger_node_processing(cx, "Added Gowall step...");
                                                })))
                                                .child(Button::new("btn_add_wgsl").disabled(is_loading).child("+ WGSL Shader").small().outline().cursor_pointer().on_click(cx.listener(|this, _, _, cx| {
                                                    let next_id = this.app.theme_chain.iter().map(|n| n.id).max().unwrap_or(0) + 1;
                                                    let theme = this.app.current_theme.clone();
                                                    this.app.theme_chain.push(crate::app::state::ThemeChainNode {
                                                        id: next_id,
                                                        op: crate::app::state::PipelineOp::Shader("CRT Scanlines".to_string(), [1.0, 1.0, 1.0, 1.0]),
                                                        theme,
                                                        enabled: true,
                                                        bit_depth: this.app.global_bit_depth,
                                                    });
                                                    this.app.chaining_mode = true;
                                                    this.trigger_node_processing(cx, "Added Shader step...");
                                                })))
                                                .child(div().w_px().h_6().bg(cx.theme().border))
                                                .child(Button::new("btn_export_pipe").disabled(is_loading).tooltip("Export Pipeline").small().outline().cursor_pointer().on_click(cx.listener(|this, _, _, cx| {
                                                    let chain_str = crate::app::state::export_pipeline_to_string(&this.app.theme_chain);
                                                    cx.spawn(async move |this, cx| {
                                                        if let Some(handle) = rfd::AsyncFileDialog::new().set_file_name("pipeline.wallpipe").save_file().await {
                                                            let _ = std::fs::write(handle.path(), chain_str);
                                                            let _ = this.update(cx, |view, cx| {
                                                                view.app.state = crate::app::AppState::Notice("Pipeline exported successfully!".to_string());
                                                                cx.notify();
                                                            });
                                                        }
                                                    }).detach();
                                                })))
                                                .child(Button::new("btn_import_pipe").disabled(is_loading).tooltip("Import Pipeline").small().outline().cursor_pointer().on_click(cx.listener(|_this, _, _, cx| {
                                                    cx.spawn(async move |this, cx| {
                                                        if let Some(handle) = rfd::AsyncFileDialog::new().add_filter("Wallmod Pipeline", &["wallpipe", "json"]).pick_file().await {
                                                            if let Ok(content) = std::fs::read_to_string(handle.path()) {
                                                                let imported = crate::app::state::import_pipeline_from_string(&content);
                                                                if !imported.is_empty() {
                                                                    let _ = this.update(cx, |view, cx| {
                                                                        view.app.theme_chain = imported;
                                                                        view.app.chaining_mode = true;
                                                                        view.trigger_node_processing(cx, "Imported pipeline chain loaded...");
                                                                    });
                                                                }
                                                            }
                                                        }
                                                    }).detach();
                                                })))
                                        )
                                )
                                .child(
                                    div().flex().flex_wrap().gap_4().items_center().w_full().pb_6()
                                        // Node 0: Original Image Source
                                        .child(
                                            v_flex().w(px(260.0)).p_4().border_2().border_color(cx.theme().primary).rounded_xl().bg(cx.theme().background).gap_3()
                                                .child(h_flex().gap_2().items_center().child(gpui::svg().path("folder.svg").size_5().text_color(cx.theme().primary)).child(div().font_bold().child("Input Source")))
                                                .child(div().text_xs().text_color(cx.theme().muted_foreground).child("Original un-graded wallpaper image data"))
                                                .child(div().text_xs().font_bold().p_2().bg(cx.theme().secondary).rounded_md().child({
                                                    if let Some(p) = &preview_path {
                                                        let s = p.file_name().unwrap_or_default().to_string_lossy().to_string();
                                                        if s.len() > 24 { format!("{}...", &s[..21]) } else { s }
                                                    } else {
                                                        "No file".to_string()
                                                    }
                                                }))
                                        )
                                        .child(div().text_xl().font_bold().text_color(cx.theme().primary).child("➔"))
                                        // Chain nodes
                                        .children(chain.iter().map(|node| {
                                            let nid = node.id;
                                            let nname = node.op.display_name();
                                            let short_name = if nname.len() > 22 { format!("{}...", &nname[..19]) } else { nname };
                                            let nenabled = node.enabled;
                                            let nbd = node.bit_depth;
                                            let node_el = v_flex().w(px(320.0)).p_4().border_1().border_color(if nenabled { cx.theme().primary } else { cx.theme().border }).rounded_xl().bg(cx.theme().background).gap_3().opacity(if nenabled { 1.0 } else { 0.5 })
                                                .child(
                                                    h_flex().justify_between().items_center()
                                                        .child(h_flex().gap_2().items_center().child(gpui::svg().path("palette.svg").size_4().text_color(cx.theme().primary)).child(div().font_bold().text_xs().child(format!("#{}: {}", nid, short_name))))
                                                        .child(Button::new(format!("toggle_n_{}", nid)).disabled(is_loading).child(gpui::svg().path(if nenabled { "check.svg" } else { "close.svg" }).size_4().text_color(if nenabled { cx.theme().primary } else { cx.theme().muted_foreground })).small().outline().cursor_pointer().on_click(cx.listener(move |this, _, _, cx| {
                                                            if let Some(n) = this.app.theme_chain.iter_mut().find(|x| x.id == nid) {
                                                                n.enabled = !n.enabled;
                                                            }
                                                            this.trigger_node_processing(cx, "Toggling node...");
                                                        })))
                                                )
                                                .child(div().text_xs().text_color(cx.theme().muted_foreground).child(format!("Color Style: {}", nbd.display_name())))
                                                .child(
                                                    h_flex().gap_1().w_full().pt_1()
                                                        .child(Button::new(format!("bd32_{}", nid)).disabled(is_loading).child("32b").small().flex_1().selected(nbd == backend::types::BitDepthStyle::Bit32).cursor_pointer().on_click(cx.listener(move |this, _, _, cx| {
                                                            if let Some(n) = this.app.theme_chain.iter_mut().find(|x| x.id == nid) { n.bit_depth = backend::types::BitDepthStyle::Bit32; }
                                                            this.trigger_node_processing(cx, "Updating node bit depth...");
                                                        })))
                                                        .child(Button::new(format!("bd16_{}", nid)).disabled(is_loading).child("16b").small().flex_1().selected(nbd == backend::types::BitDepthStyle::Bit16).cursor_pointer().on_click(cx.listener(move |this, _, _, cx| {
                                                            if let Some(n) = this.app.theme_chain.iter_mut().find(|x| x.id == nid) { n.bit_depth = backend::types::BitDepthStyle::Bit16; }
                                                            this.trigger_node_processing(cx, "Updating node bit depth...");
                                                        })))
                                                        .child(Button::new(format!("bd8_{}", nid)).disabled(is_loading).child("8b").small().flex_1().selected(nbd == backend::types::BitDepthStyle::Bit8).cursor_pointer().on_click(cx.listener(move |this, _, _, cx| {
                                                            if let Some(n) = this.app.theme_chain.iter_mut().find(|x| x.id == nid) { n.bit_depth = backend::types::BitDepthStyle::Bit8; }
                                                            this.trigger_node_processing(cx, "Updating node bit depth...");
                                                        })))
                                                )

                                                .child(
                                                    match &node.op {
                                                        crate::app::state::PipelineOp::Theme(_, op) => {
                                                            h_flex().gap_2().items_center().justify_between()
                                                                .child(div().text_xs().child(format!("Opacity: {:.0}%", op * 100.0)))
                                                                .child(h_flex().gap_1()
                                                                    .child(Button::new(format!("thm_sub_{}", nid)).child("-").small().outline().on_click(cx.listener(move |this, _, _, cx| {
                                                                        if let Some(n) = this.app.theme_chain.iter_mut().find(|x| x.id == nid) {
                                                                            if let crate::app::state::PipelineOp::Theme(_, o) = &mut n.op { *o = (*o - 0.1).max(0.0); }
                                                                        }
                                                                        this.trigger_node_processing(cx, "Tweaking opacity...");
                                                                    })))
                                                                    .child(Button::new(format!("thm_add_{}", nid)).child("+").small().outline().on_click(cx.listener(move |this, _, _, cx| {
                                                                        if let Some(n) = this.app.theme_chain.iter_mut().find(|x| x.id == nid) {
                                                                            if let crate::app::state::PipelineOp::Theme(_, o) = &mut n.op { *o = (*o + 0.1).min(1.0); }
                                                                        }
                                                                        this.trigger_node_processing(cx, "Tweaking opacity...");
                                                                    })))
                                                                ).into_any_element()
                                                        },
                                                        crate::app::state::PipelineOp::Blur(sigma) => {
                                                            h_flex().gap_2().items_center().justify_between()
                                                                .child(div().text_xs().child(format!("Blur (Sigma): {:.1}", sigma)))
                                                                .child(h_flex().gap_1()
                                                                    .child(Button::new(format!("blr_sub_{}", nid)).child("-").small().outline().on_click(cx.listener(move |this, _, _, cx| {
                                                                        if let Some(n) = this.app.theme_chain.iter_mut().find(|x| x.id == nid) {
                                                                            if let crate::app::state::PipelineOp::Blur(s) = &mut n.op { *s = (*s - 1.0).max(0.0); }
                                                                        }
                                                                        this.trigger_node_processing(cx, "Tweaking blur...");
                                                                    })))
                                                                    .child(Button::new(format!("blr_add_{}", nid)).child("+").small().outline().on_click(cx.listener(move |this, _, _, cx| {
                                                                        if let Some(n) = this.app.theme_chain.iter_mut().find(|x| x.id == nid) {
                                                                            if let crate::app::state::PipelineOp::Blur(s) = &mut n.op { *s += 1.0; }
                                                                        }
                                                                        this.trigger_node_processing(cx, "Tweaking blur...");
                                                                    })))
                                                                ).into_any_element()
                                                        },
                                                        crate::app::state::PipelineOp::Photoshop(p) => {
                                                            h_flex().gap_2().items_center().justify_between()
                                                                .child(div().text_xs().child(format!("B: {}, C: {:.0}%", p.brightness, p.contrast)))
                                                                .child(h_flex().gap_1()
                                                                    .child(Button::new(format!("ps_sub_{}", nid)).child("-").small().outline().on_click(cx.listener(move |this, _, _, cx| {
                                                                        if let Some(n) = this.app.theme_chain.iter_mut().find(|x| x.id == nid) {
                                                                            if let crate::app::state::PipelineOp::Photoshop(p) = &mut n.op { p.brightness -= 1; }
                                                                        }
                                                                        this.trigger_node_processing(cx, "Tweaking PS...");
                                                                    })))
                                                                    .child(Button::new(format!("ps_add_{}", nid)).child("+").small().outline().on_click(cx.listener(move |this, _, _, cx| {
                                                                        if let Some(n) = this.app.theme_chain.iter_mut().find(|x| x.id == nid) {
                                                                            if let crate::app::state::PipelineOp::Photoshop(p) = &mut n.op { p.brightness += 1; }
                                                                        }
                                                                        this.trigger_node_processing(cx, "Tweaking PS...");
                                                                    })))
                                                                ).into_any_element()
                                                        },
                                                        crate::app::state::PipelineOp::Gowall(tool, param) => {
                                                            let ve = cx.entity().clone();
                                                            let param_clone = param.clone();
                                                            let tool_clone = *tool;
                                                            let is_recolor = *tool == crate::app::gowall_state::GowallTool::Recolor;

                                                            let tool_name = match tool_clone {
                                                                crate::app::gowall_state::GowallTool::Recolor => "Recolor",
                                                                crate::app::gowall_state::GowallTool::Effects => "Effects",
                                                                crate::app::gowall_state::GowallTool::Upscale => "Upscale",
                                                                crate::app::gowall_state::GowallTool::PixelArt => "PixelArt",
                                                                crate::app::gowall_state::GowallTool::ReplaceColor => "Remove BG",
                                                                crate::app::gowall_state::GowallTool::Resize => "Resize",
                                                                crate::app::gowall_state::GowallTool::Extract => "Extract",
                                                                crate::app::gowall_state::GowallTool::Compress => "Compress",

                                                                _ => "Unknown"
                                                            };

                                                            v_flex().gap_2().w_full().child(
                                                                h_flex().gap_2().items_center().justify_between()
                                                                    .child(div().text_xs().child("Tool:"))
                                                                    .child(
                                                                        Button::new(format!("gw_tool_dd_{}", nid)).disabled(is_loading)
                                                                            .label(tool_name)
                                                                            .small().outline()
                                                                            .dropdown_menu({ let ve = ve.clone(); move |mut menu, window, _| {
                                                                                let tools = [
                                                                                    (crate::app::gowall_state::GowallTool::Recolor, "Recolor"),
                                                                                    (crate::app::gowall_state::GowallTool::Effects, "Effects"),
                                                                                    (crate::app::gowall_state::GowallTool::Upscale, "Upscale"),
                                                                                    (crate::app::gowall_state::GowallTool::PixelArt, "PixelArt"),
                                                                                    (crate::app::gowall_state::GowallTool::ReplaceColor, "Remove BG"),
                                                                                    (crate::app::gowall_state::GowallTool::Resize, "Resize"),
                                                                                ];
                                                                                for (t, name) in tools {
                                                                                    let ve = ve.clone();
                                                                                    menu = menu.item(
                                                                                        PopupMenuItem::new(name)
                                                                                            .on_click(window.listener_for(&ve, move |this, _, _, cx| {
                                                                                                if let Some(n) = this.app.theme_chain.iter_mut().find(|x| x.id == nid) {
                                                                                                    if let crate::app::state::PipelineOp::Gowall(ref mut current_tool, ref mut p) = n.op {
                                                                                                        *current_tool = t;
                                                                                                        // set a reasonable default param
                                                                                                        if t == crate::app::gowall_state::GowallTool::Recolor {
                                                                                                            *p = "catppuccin-mocha".to_string();
                                                                                                        } else if t == crate::app::gowall_state::GowallTool::Effects {
                                                                                                            *p = "invert".to_string();
                                                                                                        } else {
                                                                                                            *p = "".to_string();
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                                this.trigger_node_processing(cx, "Changed Gowall tool...");
                                                                                            }))
                                                                                    );
                                                                                }
                                                                                menu
                                                                            }})
                                                                    )
                                                            ).child(
                                                                h_flex().gap_2().items_center().justify_between()
                                                                    .child(div().text_xs().child("Config:"))
                                                                    .child(
                                                                        Button::new(format!("gw_dd_{}", nid)).disabled(is_loading)
                                                                            .label(if param_clone.is_empty() { "N/A".to_string() } else { param_clone })
                                                                            .small().outline()
                                                                            .dropdown_menu(move |mut menu, window, _| {
                                                                                let options = if is_recolor {
                                                                                    crate::app::state::PRESET_NAMES.iter().map(|s| s.to_string()).collect::<Vec<_>>()
                                                                                } else if tool_clone == crate::app::gowall_state::GowallTool::Effects {
                                                                                    vec!["invert".to_string(), "grayscale".to_string(), "flip".to_string(), "mirror".to_string()]
                                                                                } else {
                                                                                    vec![]
                                                                                };
                                                                                for opt in options {
                                                                                    let o = opt.clone();
                                                                                    let ve = ve.clone();
                                                                                    menu = menu.item(
                                                                                        PopupMenuItem::new(opt)
                                                                                            .on_click(window.listener_for(&ve, move |this, _, _, cx| {
                                                                                                if let Some(n) = this.app.theme_chain.iter_mut().find(|x| x.id == nid) {
                                                                                                    if let crate::app::state::PipelineOp::Gowall(_, ref mut p) = n.op {
                                                                                                        *p = o.clone();
                                                                                                    }
                                                                                                }
                                                                                                this.trigger_node_processing(cx, "Tweaking Gowall param...");
                                                                                            }))
                                                                                    );
                                                                                }
                                                                                menu
                                                                            })
                                                                    )
                                                            ).into_any_element()
                                                        },
                                                        crate::app::state::PipelineOp::Shader(name, params) => {
                                                            let ve = cx.entity().clone();
                                                            let name_clone = name.clone();
                                                            view.shader_inputs.entry(nid).or_insert_with(|| {
                                                                [
                                                                    cx.new(|cx| gpui_component::input::InputState::new(window, cx).default_value(params[0].to_string())),
                                                                    cx.new(|cx| gpui_component::input::InputState::new(window, cx).default_value(params[1].to_string())),
                                                                    cx.new(|cx| gpui_component::input::InputState::new(window, cx).default_value(params[2].to_string())),
                                                                    cx.new(|cx| gpui_component::input::InputState::new(window, cx).default_value(params[3].to_string())),
                                                                ]
                                                            });
                                                            let inputs = view.shader_inputs.get(&nid).unwrap().clone();
                                                            let labels = backend::shaders::get_shader_param_labels(&name_clone);
                                                            v_flex().w_full().gap_2()
                                                                .child(
                                                                    Button::new(format!("dd_shader_{}", nid)).disabled(is_loading)
                                                                        .label(name_clone.clone())
                                                                        .small().outline()
                                                                        .dropdown_menu({ let ve = ve.clone(); move |mut menu, window, _| {
                                                                            for (preset_name, _) in backend::shaders::SHADER_PRESETS {
                                                                                let preset = preset_name.to_string();
                                                                                let ve = ve.clone();
                                                                                menu = menu.item(
                                                                                    PopupMenuItem::new(preset.clone())
                                                                                        .on_click(window.listener_for(&ve, move |this, _, _, cx| {
                                                                                            if let Some(n) = this.app.theme_chain.iter_mut().find(|x| x.id == nid) {
                                                                                                if let crate::app::state::PipelineOp::Shader(_, current_p) = n.op {
                                                                                                    n.op = crate::app::state::PipelineOp::Shader(preset.clone(), current_p);
                                                                                                } else {
                                                                                                    n.op = crate::app::state::PipelineOp::Shader(preset.clone(), [1.0, 1.0, 1.0, 1.0]);
                                                                                                }
                                                                                            }
                                                                                            this.trigger_node_processing(cx, "Tweaking Shader preset...");
                                                                                        }))
                                                                                );
                                                                            }
                                                                            menu
                                                                        }})
                                                                )
                                                                .child(h_flex().gap_2().items_center().w_full()
                                                                    .child(v_flex().w_full().child(div().text_xs().text_color(cx.theme().muted).child(labels[0])).child(gpui_component::input::Input::new(&inputs[0])))
                                                                    .child(v_flex().w_full().child(div().text_xs().text_color(cx.theme().muted).child(labels[1])).child(gpui_component::input::Input::new(&inputs[1])))
                                                                    .child(v_flex().w_full().child(div().text_xs().text_color(cx.theme().muted).child(labels[2])).child(gpui_component::input::Input::new(&inputs[2])))
                                                                    .child(v_flex().w_full().child(div().text_xs().text_color(cx.theme().muted).child(labels[3])).child(gpui_component::input::Input::new(&inputs[3])))
                                                                )
                                                                .child(Button::new(format!("shd_apply_{}", nid)).child("Apply Params").small().outline().on_click(cx.listener(move |this, _, _, cx| {
                                                                    if let Some(ins) = this.shader_inputs.get(&nid) {
                                                                        let p0 = ins[0].read(cx).text().to_string().parse::<f32>().unwrap_or(0.0);
                                                                        let p1 = ins[1].read(cx).text().to_string().parse::<f32>().unwrap_or(0.0);
                                                                        let p2 = ins[2].read(cx).text().to_string().parse::<f32>().unwrap_or(0.0);
                                                                        let p3 = ins[3].read(cx).text().to_string().parse::<f32>().unwrap_or(0.0);
                                                                        if let Some(n) = this.app.theme_chain.iter_mut().find(|x| x.id == nid) {
                                                                            if let crate::app::state::PipelineOp::Shader(_, ref mut p) = n.op {
                                                                                *p = [p0, p1, p2, p3];
                                                                            }
                                                                        }
                                                                        this.trigger_node_processing(cx, "Applying Shader params...");
                                                                    }
                                                                }))).into_any_element()
                                                        },
                                                        _ => div().into_any_element()
                                                    }
                                                )
                                                .child(
                                                    v_flex().gap_2().w_full().pt_1()
                                                        .child(
                                                            h_flex().gap_2().w_full()
                                                                .child(Button::new(format!("mv_l_{}", nid)).disabled(is_loading).child(gpui::svg().path("arrow-left.svg").size_3().text_color(cx.theme().primary)).tooltip("Move Left").small().outline().flex_1().cursor_pointer().on_click(cx.listener(move |this, _, _, cx| {
                                                                    if let Some(pos) = this.app.theme_chain.iter().position(|x| x.id == nid) {
                                                                        if pos > 0 {
                                                                            this.app.theme_chain.swap(pos, pos - 1);
                                                                            this.trigger_node_processing(cx, "Reordering pipeline step...");
                                                                        }
                                                                    }
                                                                })))
                                                                .child(Button::new(format!("mv_r_{}", nid)).disabled(is_loading).child(gpui::svg().path("arrow-right.svg").size_3().text_color(cx.theme().primary)).tooltip("Move Right").small().outline().flex_1().cursor_pointer().on_click(cx.listener(move |this, _, _, cx| {
                                                                    if let Some(pos) = this.app.theme_chain.iter().position(|x| x.id == nid) {
                                                                        if pos + 1 < this.app.theme_chain.len() {
                                                                            this.app.theme_chain.swap(pos, pos + 1);
                                                                            this.trigger_node_processing(cx, "Reordering pipeline step...");
                                                                        }
                                                                    }
                                                                })))
                                                        )
                                                        .child(
                                                            h_flex().gap_2().w_full()
                                                                .child(Button::new(format!("dup_{}", nid)).disabled(is_loading).child(gpui::svg().path("copy.svg").size_3().text_color(cx.theme().primary)).tooltip("Duplicate").small().outline().flex_1().cursor_pointer().on_click(cx.listener(move |this, _, _, cx| {
                                                                    if let Some(pos) = this.app.theme_chain.iter().position(|x| x.id == nid) {
                                                                        let mut cloned = this.app.theme_chain[pos].clone();
                                                                        let max_id = this.app.theme_chain.iter().map(|x| x.id).max().unwrap_or(0);
                                                                        cloned.id = max_id + 1;
                                                                        this.app.theme_chain.insert(pos + 1, cloned);
                                                                        this.trigger_node_processing(cx, "Duplicating node...");
                                                                    }
                                                                })))
                                                                .child(Button::new(format!("del_n_{}", nid)).disabled(is_loading).child(gpui::svg().path("trash.svg").size_3().text_color(gpui::Rgba { r: 0.9, g: 0.2, b: 0.2, a: 1.0 })).tooltip("Delete").small().outline().flex_1().cursor_pointer().on_click(cx.listener(move |this, _, _, cx| {
                                                                    this.app.theme_chain.retain(|x| x.id != nid);
                                                                    this.trigger_node_processing(cx, "Removing node from chain...");
                                                                })))
                                                        )
                                                );
                                            h_flex().gap_4().items_center().child(node_el).child(div().text_xl().font_bold().text_color(cx.theme().primary).child("➔")).into_any_element()
                                        }))
                                        // Final Output Node
                                        .child(
                                            v_flex().w(px(260.0)).p_4().border_2().border_color(cx.theme().primary).rounded_xl().bg(cx.theme().secondary).gap_3()
                                                .child(h_flex().gap_2().items_center().child(gpui::svg().path("check.svg").size_5().text_color(cx.theme().primary)).child(div().font_bold().child("Final Output")))
                                                .child(div().text_xs().text_color(cx.theme().muted_foreground).child(format!("Global Output Bit-Depth: {}", global_bd.display_name())))
                                                .child(Button::new("btn_view_out").disabled(is_loading).tooltip("View Output Visual").child(gpui::svg().path("check.svg").size_4().text_color(cx.theme().primary)).small().primary().w_full().cursor_pointer().on_click(cx.listener(|this, _, _, cx| {
                                                    this.app.workspace_view = crate::app::state::WorkspaceView::Standard;
                                                    cx.notify();
                                                })))
                                        )
                                )
                                .into_any_element()
}
