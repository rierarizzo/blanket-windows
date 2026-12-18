use crate::assets::icon_svg;
use blanket_core::AudioEvent;
use blanket_core::controller::{AppSnapshot, SharedController, SoundView};
use blanket_core::models::{Backdrop, Theme};
use std::sync::Arc;
use windows_reactor::*;

const DEFAULT_WIDTH: f64 = 960.0;
const WIDE_BREAKPOINT: f64 = 900.0;
const MAX_CONTENT_WIDTH: f64 = 1200.0;
const CARD_MIN_WIDTH: f64 = 260.0;
const CARD_SPACING: f64 = 16.0;

#[derive(Clone, PartialEq)]
pub struct MainWindowInput {
    pub controller: SharedController,
    pub snapshot: AppSnapshot,
    pub sync_snapshot: Callback<AppSnapshot>,
    pub closed: Callback<()>,
    pub icon_path: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Sounds,
    Settings,
}

#[derive(Clone)]
pub enum WindowMessage {
    TogglePlayback,
    MasterVolumePercent(f64),
    ToggleSound(&'static str, bool),
    SoundVolumePercent(&'static str, f64),
    OpenSettings,
    ShowSounds,
    ThemeIndex(Option<usize>),
    BackdropIndex(Option<usize>),
    WindowSize(WindowSize),
    AudioEvent(AudioEvent),
}

pub struct MainWindow {
    controller: SharedController,
    snapshot: AppSnapshot,
    sync_snapshot: Callback<AppSnapshot>,
    closed: Option<Callback<()>>,
    icon_path: String,
    page: Page,
    wide: bool,
    columns: usize,
}

impl Component for MainWindow {
    type Input = MainWindowInput;
    type Message = WindowMessage;

    fn create(input: &MainWindowInput, context: &ComponentContext<Self>) -> Self {
        let completion = context.completion();
        let audio = input.controller.borrow().audio();
        audio.set_event_handler(Some(Arc::new(move |event| {
            let _ = completion
                .clone()
                .complete(WindowMessage::AudioEvent(event));
        })));
        let (wide, columns) = layout_for_width(DEFAULT_WIDTH);
        Self {
            controller: input.controller.clone(),
            snapshot: input.snapshot.clone(),
            sync_snapshot: input.sync_snapshot.clone(),
            closed: Some(input.closed.clone()),
            icon_path: input.icon_path.clone(),
            page: Page::Sounds,
            wide,
            columns,
        }
    }

    fn input_changed(&mut self, input: &MainWindowInput, _context: &ComponentContext<Self>) {
        if input.snapshot != self.snapshot {
            self.snapshot = input.snapshot.clone();
        }
    }

    fn update(&mut self, message: WindowMessage, _context: &ComponentContext<Self>) {
        match message {
            WindowMessage::TogglePlayback => {
                self.controller.borrow_mut().toggle_playback();
                self.publish();
            }
            WindowMessage::MasterVolumePercent(percent) => {
                self.controller
                    .borrow_mut()
                    .set_master_volume((percent / 100.0) as f32);
                self.publish();
            }
            WindowMessage::ToggleSound(id, enabled) => {
                self.controller.borrow_mut().set_sound_enabled(id, enabled);
                self.publish();
            }
            WindowMessage::SoundVolumePercent(id, percent) => {
                self.controller
                    .borrow_mut()
                    .set_sound_volume(id, (percent / 100.0) as f32);
                self.publish();
            }
            WindowMessage::OpenSettings => self.page = Page::Settings,
            WindowMessage::ShowSounds => self.page = Page::Sounds,
            WindowMessage::ThemeIndex(index) => {
                let theme = match index {
                    Some(1) => Theme::Light,
                    Some(2) => Theme::Dark,
                    _ => Theme::System,
                };
                self.controller.borrow_mut().set_theme(theme);
                self.publish();
            }
            WindowMessage::BackdropIndex(index) => {
                let backdrop = match index {
                    Some(0) => Backdrop::Solid,
                    _ => Backdrop::Mica,
                };
                self.controller.borrow_mut().set_backdrop(backdrop);
                self.publish();
            }
            WindowMessage::WindowSize(size) => {
                let (wide, columns) = layout_for_width(size.width);
                self.wide = wide;
                self.columns = columns;
            }
            WindowMessage::AudioEvent(event) => {
                self.controller.borrow_mut().on_audio_event(event);
                self.publish();
            }
        }
    }

    fn view(&self, _input: &MainWindowInput, context: &mut ViewContext<Self>) -> View {
        context.window_title("Blanket");
        context.on_window_size(context.callback(WindowMessage::WindowSize));
        let theme = match self.snapshot.theme {
            Theme::System => WindowTheme::System,
            Theme::Light => WindowTheme::Light,
            Theme::Dark => WindowTheme::Dark,
        };
        let backdrop = match self.snapshot.backdrop {
            Backdrop::Solid => SystemBackdrop::None,
            Backdrop::Mica => SystemBackdrop::Mica,
        };
        context.window_visuals(
            WindowVisuals::new()
                .client_size(DEFAULT_WIDTH, 700.0)
                .constraints(WindowConstraints {
                    min_width: Some(720.0),
                    min_height: Some(540.0),
                    ..WindowConstraints::default()
                })
                .backdrop(backdrop)
                .icon(self.icon_path.as_str())
                .theme(theme),
        );

        let title_icon =
            Icon::image_file(&self.icon_path).unwrap_or_else(|_| Icon::symbol(Symbol::Audio));
        let subtitle = match self.page {
            Page::Sounds => "Listen to different sounds",
            Page::Settings => "Settings",
        };
        let title_bar = TitleBar::new()
            .title("Blanket")
            .subtitle(subtitle)
            .icon(title_icon)
            .is_back_button_visible(self.page == Page::Settings)
            .is_back_button_enabled(self.page == Page::Settings)
            .is_pane_toggle_button_visible(false)
            .on_back_requested(context.message(WindowMessage::ShowSounds));

        let body: View = match self.page {
            Page::Sounds => self.main_page(context),
            Page::Settings => settings_page(&self.snapshot, context),
        };

        let mut root = Grid::new()
            .rows([GridLength::Auto, GridLength::STAR])
            .children((title_bar, Border::new().grid_row(1).content(body)));
        if self.snapshot.backdrop == Backdrop::Solid {
            root = root.background(ThemeBrush::SolidBackground);
        }
        root.into()
    }
}

impl MainWindow {
    fn publish(&mut self) {
        let snapshot = self.controller.borrow().snapshot();
        self.snapshot = snapshot.clone();
        self.sync_snapshot.call(snapshot);
    }

    fn main_page(&self, context: &mut ViewContext<Self>) -> View {
        let horizontal_padding = if self.wide { 32.0 } else { 16.0 };
        let vertical_padding = if self.wide {
            (28.0, 48.0)
        } else {
            (20.0, 40.0)
        };
        let max_width = MAX_CONTENT_WIDTH - horizontal_padding * 2.0;

        let title_block = StackPanel::new().spacing(4.0).children((
            TextBlock::new()
                .text("Sounds")
                .font_size(28.0)
                .font_weight(FontWeight::SEMI_BOLD)
                .automation_heading_level(AutomationHeadingLevel::Level1),
            TextBlock::new()
                .text("Mix a space that helps you focus or rest.")
                .opacity(0.66)
                .text_wrapping(TextWrapping::Wrap),
        ));

        let play_text = if self.snapshot.is_playing {
            "Pause"
        } else {
            "Play"
        };
        let play_glyph = if self.snapshot.is_playing {
            "\u{E769}"
        } else {
            "\u{E768}"
        };
        let play_button = Button::new()
            .style(ButtonStyle::Accent)
            .width(40.0)
            .height(40.0)
            .padding(0.0)
            .is_enabled(self.snapshot.has_active_sounds)
            .automation_name(play_text)
            .on_click(context.message(WindowMessage::TogglePlayback))
            .key_accelerators(KeyAccelerators::new([KeyAccelerator::new(
                AcceleratorKey::P,
                AcceleratorModifiers::None,
                context.message(WindowMessage::TogglePlayback),
            )]))
            .content(FontIcon::new().glyph(play_glyph).font_size(16.0))
            .tooltip(if self.snapshot.is_playing {
                "Pause (P)"
            } else {
                "Play (P)"
            });

        let master_percent = format!("{:.0}%", (self.snapshot.master_volume * 100.0).round());
        let master_volume = StackPanel::new()
            .orientation(Orientation::Horizontal)
            .spacing(8.0)
            .vertical_alignment(VerticalAlignment::Center)
            .children((
                FontIcon::new()
                    .glyph("\u{E767}")
                    .font_size(16.0)
                    .foreground(ThemeBrush::PrimaryText)
                    .opacity(0.66)
                    .vertical_alignment(VerticalAlignment::Center),
                Slider::new()
                    .width(140.0)
                    .minimum(0.0)
                    .maximum(100.0)
                    .step_frequency(1.0)
                    .value((f64::from(self.snapshot.master_volume) * 100.0).round())
                    .automation_name("Master volume")
                    .on_value_changed(context.callback(WindowMessage::MasterVolumePercent)),
                TextBlock::new()
                    .width(38.0)
                    .text(master_percent)
                    .font_size(12.0)
                    .opacity(0.66)
                    .text_alignment(TextAlignment::Right)
                    .vertical_alignment(VerticalAlignment::Center),
            ));

        let settings_button = Button::new()
            .width(40.0)
            .height(40.0)
            .padding(0.0)
            .automation_name("Settings")
            .on_click(context.message(WindowMessage::OpenSettings))
            .content(FontIcon::new().glyph("\u{E713}").font_size(16.0))
            .tooltip("Settings");

        let commands = StackPanel::new()
            .orientation(Orientation::Horizontal)
            .spacing(12.0)
            .vertical_alignment(VerticalAlignment::Center)
            .children((play_button, master_volume, settings_button));

        let header = if self.wide {
            Grid::new()
                .columns([GridLength::STAR, GridLength::Auto])
                .column_spacing(24.0)
                .children((
                    title_block,
                    commands
                        .grid_column(1)
                        .vertical_alignment(VerticalAlignment::Center),
                ))
        } else {
            Grid::new()
                .rows([GridLength::Auto, GridLength::Auto])
                .row_spacing(12.0)
                .children((
                    title_block,
                    commands
                        .grid_row(1)
                        .horizontal_alignment(HorizontalAlignment::Left),
                ))
        };

        let error_message = self.snapshot.error.clone().unwrap_or_default();
        let info_bar = InfoBar::new()
            .title("Audio unavailable")
            .message(error_message)
            .severity(InfoBarSeverity::Error)
            .is_closable(false)
            .is_open(self.snapshot.has_error())
            .automation_live_setting(AutomationLiveSetting::Assertive);

        let cards = build_sound_grid(&self.snapshot, self.columns, context);

        let content = Grid::new()
            .rows([GridLength::Auto, GridLength::Auto, GridLength::Auto])
            .row_spacing(20.0)
            .max_width(max_width)
            .horizontal_alignment(HorizontalAlignment::Stretch)
            .children((header.grid_row(0), info_bar.grid_row(1), cards.grid_row(2)));

        ScrollViewer::new()
            .horizontal_scroll_bar_visibility(ScrollBarVisibility::Disabled)
            .vertical_scroll_bar_visibility(ScrollBarVisibility::Auto)
            .content(
                Border::new()
                    .padding(Thickness::new(
                        horizontal_padding,
                        vertical_padding.0,
                        horizontal_padding,
                        vertical_padding.1,
                    ))
                    .content(content),
            )
            .into()
    }
}

impl Drop for MainWindow {
    fn drop(&mut self) {
        self.controller.borrow().audio().set_event_handler(None);
        if let Some(closed) = self.closed.take() {
            closed.call(());
        }
    }
}

fn layout_for_width(width: f64) -> (bool, usize) {
    let wide = width >= WIDE_BREAKPOINT;
    let horizontal_padding = if wide { 64.0 } else { 32.0 };
    let inner = width.min(MAX_CONTENT_WIDTH) - horizontal_padding;
    let columns = ((inner + CARD_SPACING) / (CARD_MIN_WIDTH + CARD_SPACING)).floor() as usize;
    (wide, columns.clamp(1, 5))
}

fn build_sound_grid(
    snapshot: &AppSnapshot,
    columns: usize,
    context: &mut ViewContext<MainWindow>,
) -> Grid {
    let rows = snapshot.sounds.len().div_ceil(columns.max(1));
    let mut children = Vec::with_capacity(snapshot.sounds.len());
    for (index, sound) in snapshot.sounds.iter().enumerate() {
        let row = index / columns.max(1);
        let column = index % columns.max(1);
        children.push(build_sound_card(sound, row, column, context));
    }
    Grid::new()
        .rows(std::iter::repeat_n(GridLength::Auto, rows))
        .columns(std::iter::repeat_n(GridLength::STAR, columns.max(1)))
        .row_spacing(CARD_SPACING)
        .column_spacing(CARD_SPACING)
        .children(children)
}

fn build_sound_card(
    sound: &SoundView,
    row: usize,
    column: usize,
    context: &mut ViewContext<MainWindow>,
) -> View {
    let id = sound.id;
    let title = sound.title;
    let enabled = sound.is_enabled;

    let icon = Image::new()
        .source_svg(EncodedImage::from_static(icon_svg(id)))
        .width(28.0)
        .height(28.0)
        .stretch(Stretch::Uniform)
        .opacity(if enabled { 1.0 } else { 0.68 })
        .horizontal_alignment(HorizontalAlignment::Center)
        .vertical_alignment(VerticalAlignment::Center);
    let mut icon_layers: Vec<View> = Vec::with_capacity(2);
    if enabled {
        icon_layers.push(
            Border::new()
                .background(ThemeBrush::Accent)
                .opacity(0.16)
                .corner_radius(8.0)
                .into(),
        );
    }
    icon_layers.push(icon.into());
    let icon_tile = Border::new()
        .width(44.0)
        .height(44.0)
        .vertical_alignment(VerticalAlignment::Center)
        .background(ThemeBrush::SolidBackground)
        .border_brush(ThemeBrush::CardStroke)
        .border_thickness(1.0)
        .corner_radius(8.0)
        .content(Grid::new().children(icon_layers));

    let toggle = ToggleSwitch::new()
        .is_on(enabled)
        .min_width(0.0)
        .vertical_alignment(VerticalAlignment::Center)
        .automation_name(format!("Turn {title} on or off"))
        .on_content(TextBlock::new().text(""))
        .off_content(TextBlock::new().text(""))
        .on_toggled(context.callback(move |value| WindowMessage::ToggleSound(id, value)));

    let top_row = Grid::new()
        .columns([GridLength::Auto, GridLength::STAR, GridLength::Auto])
        .column_spacing(12.0)
        .children((
            icon_tile,
            TextBlock::new()
                .grid_column(1)
                .text(title)
                .font_size(14.0)
                .font_weight(FontWeight::SEMI_BOLD)
                .vertical_alignment(VerticalAlignment::Center)
                .text_wrapping(TextWrapping::Wrap),
            toggle.grid_column(2),
        ));

    let volume_percent = format!("{:.0}%", (sound.volume * 100.0).round());
    let volume_row = Grid::new()
        .grid_row(1)
        .columns([GridLength::Auto, GridLength::STAR, GridLength::Auto])
        .column_spacing(8.0)
        .children((
            FontIcon::new()
                .glyph("\u{E767}")
                .font_size(14.0)
                .foreground(ThemeBrush::PrimaryText)
                .opacity(0.66)
                .vertical_alignment(VerticalAlignment::Center),
            Slider::new()
                .grid_column(1)
                .minimum(0.0)
                .maximum(100.0)
                .step_frequency(1.0)
                .value((f64::from(sound.volume) * 100.0).round())
                .automation_name(format!("{title} volume"))
                .on_value_changed(
                    context.callback(move |value| WindowMessage::SoundVolumePercent(id, value)),
                ),
            TextBlock::new()
                .grid_column(2)
                .width(36.0)
                .text(volume_percent)
                .font_size(12.0)
                .opacity(0.66)
                .text_alignment(TextAlignment::Right)
                .vertical_alignment(VerticalAlignment::Center),
        ));

    Border::new()
        .grid_row(row as i32)
        .grid_column(column as i32)
        .min_height(124.0)
        .padding(16.0)
        .background(ThemeBrush::CardBackground)
        .border_brush(if enabled {
            ThemeBrush::Accent
        } else {
            ThemeBrush::CardStroke
        })
        .border_thickness(1.0)
        .corner_radius(8.0)
        .content(
            Grid::new()
                .rows([GridLength::Auto, GridLength::Auto])
                .row_spacing(12.0)
                .children((top_row, volume_row)),
        )
        .into()
}

fn settings_page(snapshot: &AppSnapshot, context: &mut ViewContext<MainWindow>) -> View {
    let selected_index = match snapshot.theme {
        Theme::System => 0usize,
        Theme::Light => 1,
        Theme::Dark => 2,
    };
    let theme_combo = ComboBox::new()
        .min_width(180.0)
        .vertical_alignment(VerticalAlignment::Center)
        .automation_name("App theme")
        .items_source(["Use system setting", "Light", "Dark"])
        .selected_index(Some(selected_index))
        .on_selection_changed(context.callback(WindowMessage::ThemeIndex));

    let theme_card = Border::new()
        .padding(20.0)
        .background(ThemeBrush::CardBackground)
        .border_brush(ThemeBrush::CardStroke)
        .border_thickness(1.0)
        .corner_radius(8.0)
        .content(
            Grid::new()
                .columns([GridLength::STAR, GridLength::Auto])
                .column_spacing(16.0)
                .children((
                    StackPanel::new().spacing(4.0).children((
                        TextBlock::new()
                            .text("App theme")
                            .font_size(14.0)
                            .font_weight(FontWeight::SEMI_BOLD),
                        TextBlock::new()
                            .text("Choose how Blanket looks on this device.")
                            .font_size(12.0)
                            .opacity(0.66)
                            .text_wrapping(TextWrapping::Wrap),
                    )),
                    theme_combo.grid_column(1),
                )),
        );

    let backdrop_index = match snapshot.backdrop {
        Backdrop::Solid => 0usize,
        Backdrop::Mica => 1,
    };
    let backdrop_combo = ComboBox::new()
        .min_width(180.0)
        .vertical_alignment(VerticalAlignment::Center)
        .automation_name("Window background")
        .items_source(["Solid", "Mica"])
        .selected_index(Some(backdrop_index))
        .on_selection_changed(context.callback(WindowMessage::BackdropIndex));

    let backdrop_card = Border::new()
        .padding(20.0)
        .background(ThemeBrush::CardBackground)
        .border_brush(ThemeBrush::CardStroke)
        .border_thickness(1.0)
        .corner_radius(8.0)
        .content(
            Grid::new()
                .columns([GridLength::STAR, GridLength::Auto])
                .column_spacing(16.0)
                .children((
                    StackPanel::new().spacing(4.0).children((
                        TextBlock::new()
                            .text("Window background")
                            .font_size(14.0)
                            .font_weight(FontWeight::SEMI_BOLD),
                        TextBlock::new()
                            .text("Choose the material behind the sound mixer.")
                            .font_size(12.0)
                            .opacity(0.66)
                            .text_wrapping(TextWrapping::Wrap),
                    )),
                    backdrop_combo.grid_column(1),
                )),
        );

    let general_section = StackPanel::new().spacing(8.0).children((
        TextBlock::new()
            .text("General")
            .font_size(14.0)
            .font_weight(FontWeight::SEMI_BOLD)
            .automation_heading_level(AutomationHeadingLevel::Level2),
        StackPanel::new()
            .spacing(12.0)
            .children((theme_card, backdrop_card)),
    ));

    let version = env!("CARGO_PKG_VERSION");
    let about_card = Border::new()
        .padding(20.0)
        .background(ThemeBrush::CardBackground)
        .border_brush(ThemeBrush::CardStroke)
        .border_thickness(1.0)
        .corner_radius(8.0)
        .content(
            Grid::new()
                .columns([GridLength::STAR, GridLength::Auto])
                .column_spacing(16.0)
                .children((
                    StackPanel::new().spacing(4.0).children((
                        TextBlock::new()
                            .text("Blanket")
                            .font_size(14.0)
                            .font_weight(FontWeight::SEMI_BOLD),
                        TextBlock::new()
                            .text("Ambient sounds for focus and rest.")
                            .font_size(12.0)
                            .opacity(0.66)
                            .text_wrapping(TextWrapping::Wrap),
                    )),
                    StackPanel::new()
                        .grid_column(1)
                        .spacing(2.0)
                        .horizontal_alignment(HorizontalAlignment::Right)
                        .children((
                            TextBlock::new()
                                .text("Version")
                                .font_size(12.0)
                                .opacity(0.66)
                                .horizontal_alignment(HorizontalAlignment::Right),
                            TextBlock::new()
                                .text(version)
                                .horizontal_alignment(HorizontalAlignment::Right),
                        )),
                )),
        );

    let about_section = StackPanel::new().spacing(8.0).children((
        TextBlock::new()
            .text("About")
            .font_size(14.0)
            .font_weight(FontWeight::SEMI_BOLD)
            .automation_heading_level(AutomationHeadingLevel::Level2),
        about_card,
    ));

    let content = Grid::new()
        .max_width(MAX_CONTENT_WIDTH - 32.0)
        .horizontal_alignment(HorizontalAlignment::Stretch)
        .children((StackPanel::new().spacing(20.0).children((
            TextBlock::new()
                .text("Settings")
                .font_size(28.0)
                .font_weight(FontWeight::SEMI_BOLD)
                .automation_heading_level(AutomationHeadingLevel::Level1),
            general_section,
            about_section,
        )),));

    ScrollViewer::new()
        .horizontal_scroll_bar_visibility(ScrollBarVisibility::Disabled)
        .vertical_scroll_bar_visibility(ScrollBarVisibility::Auto)
        .content(
            Border::new()
                .padding(Thickness::new(16.0, 20.0, 16.0, 40.0))
                .content(content),
        )
        .into()
}
