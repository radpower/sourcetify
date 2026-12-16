//! Level 5 overlays, onboarding wizard, PKCE login, settings (with 6-theme gallery
//! and GitHub auto-updater), command palette, context menus, keyboard shortcuts cheat sheet,
//! and non-blocking toast stack.
//!
//! Strictly follows `docs/design/05-onboarding-auth-and-overlays.md` and
//! `crates/sourcetify-ui/src/tokens.rs` (zero UI-thread I/O, zero raw hex colors,
//! `Elevation::overlay_shadow(p)` restricted to L5 overlays, 120Hz springs via `UiAnimations`).

use std::time::Instant;

use iced::widget::{
    button, center, column, container, mouse_area, opaque, pick_list, progress_bar, row, rule,
    scrollable, space, stack, text_input, toggler,
};
use iced::{Alignment, Background, Color, Element, Length, Padding, Theme};
use sourcetify_core::{
    AudioBackendKind, AudioQuality, DeviceInfo, NotificationLevel, ThemeId, UpdateInfo,
    UpdateStatus,
};

use crate::icons::{self, IconId, IconSize};
use crate::state::{
    ActiveModal, AuthUiStage, ContextMenuState, ContextMenuTarget, OnboardingStep,
    PALETTE_COMMANDS, PaletteCommand, SettingsTab, ToastAction, ToastItem, UiMessage, UiState,
    command_palette_input_id,
};
use crate::themes;
use crate::tokens::{self, Elevation, Fonts, Layout, Radius, Spacing, ThemePalette, Typography};

const SPOTIFY_DASHBOARD_URL: &str = "https://developer.spotify.com/dashboard";
const GITHUB_RELEASES_URL: &str = "https://github.com/radpower/sourcetify/releases";
const GITHUB_REPO_SLUG: &str = "radpower/sourcetify";
const CONTEXT_MENU_WIDTH: f32 = 224.0;
const TOAST_WIDTH: f32 = 360.0;

/// Filters canonical `PALETTE_COMMANDS` for the `Ctrl+K` Command Palette.
///
/// Strips any leading `>` command-mode prefix and matches case-insensitively.
#[must_use]
pub fn filter_palette_commands(query: &str) -> Vec<(usize, &'static PaletteCommand)> {
    let q = query.trim().to_ascii_lowercase();
    let needle = q.trim_start_matches('>').trim();
    PALETTE_COMMANDS
        .iter()
        .enumerate()
        .filter(|(_, cmd)| needle.is_empty() || cmd.search_key.contains(needle))
        .collect()
}

/// Formats an update asset byte size as human-readable megabytes.
#[must_use]
pub fn format_asset_size_mb(bytes: u64) -> String {
    let mb = bytes as f64 / (1024.0 * 1024.0);
    format!("{mb:.1} MB")
}

/// Wraps the base desktop shell with non-blocking Level 5 overlays:
/// Toast stack (L5b), Context Menu (L5c), and Scrimmed Modals / Command Palette (L5d).
#[must_use]
pub fn wrap_with_overlays<'a>(
    state: &'a UiState,
    base: Element<'a, UiMessage>,
) -> Element<'a, UiMessage> {
    let p = themes::palette(state.settings.theme);
    let mut layers: Vec<Element<'a, UiMessage>> = vec![base];

    if !state.toasts.is_empty() {
        layers.push(view_toast_stack(state, p));
    }

    if let Some(menu) = state.context_menu.as_ref() {
        layers.push(view_context_menu(state, p, menu));
    }

    if state.active_modal != ActiveModal::None {
        layers.push(view_active_modal(state, p));
    }

    stack(layers)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

// ============================================================================
// Scrimmed Modal & Command Palette Dispatcher (L5d)
// ============================================================================

fn view_active_modal<'a>(state: &'a UiState, p: &'static ThemePalette) -> Element<'a, UiMessage> {
    let dismissible_by_scrim =
        !(state.active_modal == ActiveModal::Onboarding && state.settings.client_id.is_none());

    let modal_content: Element<'a, UiMessage> = match state.active_modal {
        ActiveModal::None => space().into(),
        ActiveModal::Onboarding => view_onboarding_modal(state, p),
        ActiveModal::Settings => view_settings_modal(state, p),
        ActiveModal::DevicePicker => view_device_picker_modal(state, p),
        ActiveModal::CommandPalette => view_command_palette(state, p),
        ActiveModal::Shortcuts => view_shortcuts_modal(p),
    };

    let progress = if state.settings.reduced_motion {
        1.0
    } else {
        state.anim.modal_progress.value.clamp(0.0, 1.0)
    };
    let entrance_offset = (1.0 - progress) * 14.0;

    let positioned: Element<'a, UiMessage> = if state.active_modal == ActiveModal::CommandPalette {
        container(opaque(modal_content))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .padding(Padding {
                top: Layout::TITLEBAR_HEIGHT + Spacing::XL + entrance_offset,
                right: Spacing::BASE,
                bottom: Spacing::BASE,
                left: Spacing::BASE,
            })
            .into()
    } else {
        center(opaque(modal_content))
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: Spacing::BASE + entrance_offset,
                right: Spacing::BASE,
                bottom: Spacing::BASE,
                left: Spacing::BASE,
            })
            .into()
    };

    let scrim_box = container(positioned)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(animated_scrim_container(p, progress));

    let area = mouse_area(scrim_box);
    if dismissible_by_scrim {
        area.on_press(UiMessage::CloseModal).into()
    } else {
        area.into()
    }
}

// ============================================================================
// 1. BYOA Spotify Setup Wizard & OAuth PKCE Login Modal
// ============================================================================

fn view_onboarding_modal<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
) -> Element<'a, UiMessage> {
    let can_close = state.settings.client_id.is_some();

    let mut header = row![
        container(icons::icon(
            IconId::BrandLogo,
            IconSize::XL,
            p.accent_primary
        ))
        .padding(Spacing::SM)
        .style(tokens::pill_accent_container(p)),
        column![
            Typography::text("Connect Spotify Developer App", Typography::TITLE_SECTION)
                .color(p.text_primary),
            Typography::text(
                "Bring Your Own App (BYOA) · Zero embedded secrets",
                Typography::CAPTION,
            )
            .color(p.text_secondary),
        ]
        .spacing(Spacing::XXS),
        space::horizontal(),
    ]
    .spacing(Spacing::MD)
    .align_y(Alignment::Center);

    if can_close {
        header = header.push(
            button(icons::icon(IconId::X, IconSize::SM, p.text_secondary))
                .padding(Spacing::SM)
                .style(tokens::ghost_icon_button(p))
                .on_press(UiMessage::CloseModal),
        );
    }

    let stepper = row![
        wizard_step_pill(
            p,
            1,
            "Create App",
            state.onboarding_step == OnboardingStep::CreateApp,
            state.onboarding_step != OnboardingStep::CreateApp,
            Some(UiMessage::OnboardingSetStep(OnboardingStep::CreateApp)),
        ),
        wizard_step_pill(
            p,
            2,
            "Redirect URI & Client ID",
            state.onboarding_step == OnboardingStep::RedirectAndClientId,
            state.onboarding_step == OnboardingStep::SignIn,
            Some(UiMessage::OnboardingSetStep(
                OnboardingStep::RedirectAndClientId,
            )),
        ),
        wizard_step_pill(
            p,
            3,
            "Sign In",
            state.onboarding_step == OnboardingStep::SignIn,
            state.authenticated,
            state
                .settings
                .client_id
                .as_ref()
                .map(|_| UiMessage::OnboardingSetStep(OnboardingStep::SignIn)),
        ),
    ]
    .spacing(Spacing::SM)
    .align_y(Alignment::Center);

    let step_progress = match state.onboarding_step {
        OnboardingStep::CreateApp => 33.3,
        OnboardingStep::RedirectAndClientId => 66.6,
        OnboardingStep::SignIn if state.authenticated => 100.0,
        OnboardingStep::SignIn => 92.0,
    };

    let wizard_progress = progress_bar(0.0..=100.0, step_progress)
        .length(Length::Fill)
        .girth(Length::Fixed(3.0))
        .style(accent_progress_bar(p, false));

    let step_body = match state.onboarding_step {
        OnboardingStep::CreateApp => view_wizard_step_create_app(p),
        OnboardingStep::RedirectAndClientId => view_wizard_step_client_id(state, p),
        OnboardingStep::SignIn => view_wizard_step_sign_in(state, p),
    };

    let card = column![header, stepper, wizard_progress, step_body]
        .spacing(Spacing::BASE)
        .width(Length::Fill);

    container(card)
        .width(Length::Fixed(Layout::MODAL_WIDTH_MD))
        .padding(Spacing::MODAL_PADDING)
        .style(tokens::overlay_modal_container(p))
        .into()
}

fn wizard_step_pill<'a>(
    p: &'static ThemePalette,
    num: u8,
    label: &'static str,
    active: bool,
    completed: bool,
    on_press: Option<UiMessage>,
) -> Element<'a, UiMessage> {
    let icon_or_num: Element<'a, UiMessage> = if completed && !active {
        icons::icon(IconId::Check, IconSize::XS, p.status_success).into()
    } else {
        Typography::text(format!("{num}."), Typography::MICRO)
            .color(if active {
                p.accent_primary
            } else {
                p.text_muted
            })
            .into()
    };

    let text_color = if active {
        p.accent_primary
    } else if completed {
        p.text_secondary
    } else {
        p.text_muted
    };

    let content = row![
        icon_or_num,
        Typography::text(label, Typography::CAPTION).color(text_color),
    ]
    .spacing(Spacing::XS)
    .align_y(Alignment::Center);

    let btn = button(content)
        .padding([Spacing::XS, Spacing::MD])
        .style(tokens::pill_filter_button(p, active));

    if let Some(msg) = on_press {
        btn.on_press(msg).into()
    } else {
        btn.into()
    }
}

fn view_wizard_step_create_app<'a>(p: &'static ThemePalette) -> Element<'a, UiMessage> {
    let premium_notice = container(
        row![
            icons::icon(IconId::Info, IconSize::MD, p.status_info),
            column![
                Typography::text(
                    "Spotify Premium Required for Playback",
                    Typography::BODY_PRIMARY,
                )
                .color(p.text_primary),
                Typography::text(
                    "Spotify restricts audio streaming (native WASAPI and Spotify Connect control) to Premium accounts. Free accounts can still sign in to browse playlists and search.",
                    Typography::CAPTION,
                )
                .color(p.text_secondary),
            ]
            .spacing(Spacing::XXS),
        ]
        .spacing(Spacing::MD)
        .align_y(Alignment::Start),
    )
    .width(Length::Fill)
    .padding(Spacing::CARD_PADDING)
    .style(status_callout_container(p, p.status_info));

    let instructions = column![
        numbered_step_row(
            p,
            1,
            "Open the Spotify Developer Dashboard and sign in with your Spotify account.",
        ),
        row![
            space().width(Length::Fixed(28.0)),
            button(
                row![
                    icons::icon(IconId::ExternalLink, IconSize::SM, p.text_primary),
                    Typography::text("Open Spotify Developer Dashboard", Typography::CAPTION)
                        .color(p.text_primary),
                ]
                .spacing(Spacing::SM)
                .align_y(Alignment::Center),
            )
            .padding([Spacing::SM, Spacing::MD])
            .style(tokens::secondary_button(p))
            .on_press(UiMessage::OpenExternalUrl(String::from(
                SPOTIFY_DASHBOARD_URL,
            ))),
        ],
        numbered_step_row(
            p,
            2,
            "Click \"Create app\" and enter any name (e.g. Sourcetify) and description.",
        ),
        numbered_step_row(
            p,
            3,
            "Under \"Which API/SDKs are you planning to use?\", check \"Web API\".",
        ),
    ]
    .spacing(Spacing::MD);

    let footer = row![
        Typography::text(
            "No Client Secret needed — Sourcetify uses OAuth 2.0 PKCE.",
            Typography::CAPTION,
        )
        .color(p.text_muted),
        space::horizontal(),
        button(
            row![
                Typography::text("Next: Redirect URI", Typography::BODY_PRIMARY)
                    .color(p.text_on_accent),
                icons::icon(IconId::ChevronRight, IconSize::SM, p.text_on_accent),
            ]
            .spacing(Spacing::XS)
            .align_y(Alignment::Center),
        )
        .padding([Spacing::SM, Spacing::BASE])
        .style(tokens::primary_accent_button(p))
        .on_press(UiMessage::OnboardingSetStep(
            OnboardingStep::RedirectAndClientId,
        )),
    ]
    .align_y(Alignment::Center);

    column![premium_notice, instructions, subtle_divider(p), footer]
        .spacing(Spacing::BASE)
        .into()
}

fn view_wizard_step_client_id<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
) -> Element<'a, UiMessage> {
    let redirect_uri = state.settings.redirect_uri.as_str();
    let copied_redirect = state
        .copied_redirect_until
        .is_some_and(|until| Instant::now() < until);

    let copy_btn_content = if copied_redirect {
        row![
            icons::icon(IconId::Check, IconSize::SM, p.status_success),
            Typography::text("Copied!", Typography::CAPTION).color(p.status_success),
        ]
    } else {
        row![
            icons::icon(IconId::Copy, IconSize::SM, p.text_primary),
            Typography::text("Copy", Typography::CAPTION).color(p.text_primary),
        ]
    }
    .spacing(Spacing::XS)
    .align_y(Alignment::Center);

    let redirect_box = container(
        row![
            Typography::text(redirect_uri, Typography::MONO_HUD).color(p.text_primary),
            space::horizontal(),
            button(copy_btn_content)
                .width(Length::Fixed(88.0))
                .padding([Spacing::XS, Spacing::SM])
                .style(tokens::secondary_button(p))
                .on_press(UiMessage::CopyText {
                    text: redirect_uri.to_owned(),
                    label: String::from("Redirect URI"),
                }),
        ]
        .spacing(Spacing::SM)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([Spacing::SM, Spacing::MD])
    .style(tokens::card_container(p));

    let redirect_section = column![
        Typography::text(
            "1. Add this exact Redirect URI in your Spotify App Settings, then Save:",
            Typography::BODY_PRIMARY,
        )
        .color(p.text_primary),
        redirect_box,
        Typography::text(
            "Important: Use 127.0.0.1 (Spotify rejects 'localhost' loopback URIs).",
            Typography::CAPTION,
        )
        .color(p.text_muted),
    ]
    .spacing(Spacing::XS);

    let mut client_input = text_input(
        "Paste 32-character hexadecimal Client ID...",
        &state.client_id_draft,
    )
    .font(Fonts::MONO_TABULAR_MEDIUM)
    .size(Typography::BODY_PRIMARY.size)
    .padding(Spacing::MD)
    .style(tokens::dark_text_input(p))
    .on_input(UiMessage::ClientIdDraftChanged);

    if state.client_id_valid {
        client_input = client_input.on_submit(UiMessage::SaveClientId);
    }

    let validation_row: Element<'a, UiMessage> = if state.client_id_draft.is_empty() {
        Typography::text(
            "Find Client ID in your app's Basic Information (never paste Client Secret).",
            Typography::CAPTION,
        )
        .color(p.text_muted)
        .into()
    } else if state.client_id_valid {
        row![
            icons::icon(IconId::CheckCircle, IconSize::XS, p.status_success),
            Typography::text("Valid 32-character Client ID format.", Typography::CAPTION)
                .color(p.status_success),
        ]
        .spacing(Spacing::XS)
        .align_y(Alignment::Center)
        .into()
    } else {
        row![
            icons::icon(IconId::AlertCircle, IconSize::XS, p.status_error),
            Typography::text(
                "Client ID must be 32 hexadecimal characters (0–9, a–f).",
                Typography::CAPTION,
            )
            .color(p.status_error),
        ]
        .spacing(Spacing::XS)
        .align_y(Alignment::Center)
        .into()
    };

    let client_section = column![
        Typography::text("2. Paste your Spotify Client ID:", Typography::BODY_PRIMARY)
            .color(p.text_primary),
        client_input,
        container(validation_row).height(Length::Fixed(20.0)),
    ]
    .spacing(Spacing::XS);

    let mut save_btn = button(
        row![
            Typography::text("Save & Continue", Typography::BODY_PRIMARY).color(
                if state.client_id_valid {
                    p.text_on_accent
                } else {
                    p.text_disabled
                },
            ),
            icons::icon(
                IconId::ChevronRight,
                IconSize::SM,
                if state.client_id_valid {
                    p.text_on_accent
                } else {
                    p.text_disabled
                },
            ),
        ]
        .spacing(Spacing::XS)
        .align_y(Alignment::Center),
    )
    .padding([Spacing::SM, Spacing::BASE])
    .style(tokens::primary_accent_button(p));

    if state.client_id_valid {
        save_btn = save_btn.on_press(UiMessage::SaveClientId);
    }

    let footer = row![
        button(
            row![
                icons::icon(IconId::ChevronLeft, IconSize::SM, p.text_primary),
                Typography::text("Back", Typography::BODY_PRIMARY).color(p.text_primary),
            ]
            .spacing(Spacing::XS)
            .align_y(Alignment::Center),
        )
        .padding([Spacing::SM, Spacing::MD])
        .style(tokens::secondary_button(p))
        .on_press(UiMessage::OnboardingSetStep(OnboardingStep::CreateApp)),
        space::horizontal(),
        save_btn,
    ]
    .align_y(Alignment::Center);

    column![redirect_section, client_section, subtle_divider(p), footer]
        .spacing(Spacing::BASE)
        .into()
}

fn view_wizard_step_sign_in<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
) -> Element<'a, UiMessage> {
    let masked_id = state
        .settings
        .client_id
        .as_deref()
        .map(mask_client_id)
        .unwrap_or_else(|| String::from("Not configured"));

    let client_chip = row![
        container(
            row![
                Typography::text("Client ID:", Typography::CAPTION).color(p.text_secondary),
                Typography::text(masked_id, Typography::MONO_HUD).color(p.text_primary),
            ]
            .spacing(Spacing::XS)
            .align_y(Alignment::Center),
        )
        .padding([Spacing::XS, Spacing::MD])
        .style(tokens::pill_neutral_container(p)),
        space::horizontal(),
        button(Typography::text("Edit Client ID", Typography::CAPTION).color(p.accent_primary))
            .padding([Spacing::XS, Spacing::SM])
            .style(tokens::ghost_icon_button(p))
            .on_press(UiMessage::OnboardingSetStep(
                OnboardingStep::RedirectAndClientId,
            )),
    ]
    .align_y(Alignment::Center);

    let stage_card: Element<'a, UiMessage> = match &state.auth_stage {
        AuthUiStage::SignedOut => {
            let mut continue_btn = button(
                row![
                    icons::icon(
                        IconId::ExternalLink,
                        IconSize::SM,
                        if state.settings.client_id.is_some() {
                            p.text_on_accent
                        } else {
                            p.text_disabled
                        },
                    ),
                    Typography::text("Continue in Browser", Typography::BODY_PRIMARY).color(
                        if state.settings.client_id.is_some() {
                            p.text_on_accent
                        } else {
                            p.text_disabled
                        },
                    ),
                ]
                .spacing(Spacing::SM)
                .align_y(Alignment::Center),
            )
            .padding([Spacing::MD, Spacing::LG])
            .style(tokens::primary_accent_button(p));

            if state.settings.client_id.is_some() {
                continue_btn = continue_btn.on_press(UiMessage::StartLogin);
            }

            column![
                Typography::text("Authorize with Spotify (PKCE S256)", Typography::TITLE_CARD)
                    .color(p.text_primary),
                Typography::text(
                    "Sourcetify will open your default browser to authorize playback control, Connect devices, playlists, and liked songs.",
                    Typography::BODY_SECONDARY,
                )
                .color(p.text_secondary),
                row![space::horizontal(), continue_btn],
            ]
            .spacing(Spacing::MD)
            .into()
        }
        AuthUiStage::LaunchingBrowser => column![
            Typography::text("Opening Browser…", Typography::TITLE_CARD).color(p.text_primary),
            Typography::text(
                "Preparing OAuth2 PKCE S256 challenge and loopback listener on 127.0.0.1:8888.",
                Typography::BODY_SECONDARY,
            )
            .color(p.text_secondary),
            progress_bar(0.0..=100.0, 28.0)
                .length(Length::Fill)
                .girth(Length::Fixed(4.0))
                .style(accent_progress_bar(p, false)),
            row![
                space::horizontal(),
                button(Typography::text("Cancel", Typography::CAPTION).color(p.text_primary))
                    .padding([Spacing::SM, Spacing::BASE])
                    .style(tokens::secondary_button(p))
                    .on_press(UiMessage::CancelLogin),
            ],
        ]
        .spacing(Spacing::MD)
        .into(),
        AuthUiStage::WaitingForCallback {
            authorize_url,
            elapsed_label,
            ..
        } => {
            let copied_url = state
                .copied_auth_url_until
                .is_some_and(|until| Instant::now() < until);
            let pulse = 50.0 + 42.0 * (state.anim.ambient_phase.sin() * 0.5 + 0.5);

            column![
                row![
                    icons::icon(IconId::RefreshCw, IconSize::MD, p.accent_primary),
                    Typography::text("Waiting for Spotify authorization…", Typography::TITLE_CARD)
                        .color(p.text_primary),
                ]
                .spacing(Spacing::SM)
                .align_y(Alignment::Center),
                Typography::text(
                    "Complete sign-in in your browser tab. Listening on http://127.0.0.1:8888/callback.",
                    Typography::BODY_SECONDARY,
                )
                .color(p.text_secondary),
                progress_bar(0.0..=100.0, pulse)
                    .length(Length::Fill)
                    .girth(Length::Fixed(4.0))
                    .style(accent_progress_bar(p, false)),
                Typography::text(
                    format!("Elapsed: {elapsed_label} · Times out after 02:00"),
                    Typography::MONO_TIMESTAMP,
                )
                .color(p.text_muted),
                row![
                    button(
                        row![
                            icons::icon(IconId::ExternalLink, IconSize::SM, p.text_primary),
                            Typography::text("Open Browser Again", Typography::CAPTION)
                                .color(p.text_primary),
                        ]
                        .spacing(Spacing::XS)
                        .align_y(Alignment::Center),
                    )
                    .padding([Spacing::SM, Spacing::MD])
                    .style(tokens::secondary_button(p))
                    .on_press(UiMessage::OpenExternalUrl(authorize_url.clone())),
                    button(
                        row![
                            icons::icon(
                                if copied_url {
                                    IconId::Check
                                } else {
                                    IconId::Copy
                                },
                                IconSize::SM,
                                if copied_url {
                                    p.status_success
                                } else {
                                    p.text_primary
                                },
                            ),
                            Typography::text(
                                if copied_url { "Copied!" } else { "Copy URL" },
                                Typography::CAPTION,
                            )
                            .color(if copied_url {
                                p.status_success
                            } else {
                                p.text_primary
                            }),
                        ]
                        .spacing(Spacing::XS)
                        .align_y(Alignment::Center),
                    )
                    .padding([Spacing::SM, Spacing::MD])
                    .style(tokens::secondary_button(p))
                    .on_press(UiMessage::CopyText {
                        text: authorize_url.clone(),
                        label: String::from("Spotify login URL"),
                    }),
                    space::horizontal(),
                    button(
                        row![
                            icons::icon(IconId::X, IconSize::SM, p.text_primary),
                            Typography::text("Cancel", Typography::CAPTION).color(p.text_primary),
                        ]
                        .spacing(Spacing::XS)
                        .align_y(Alignment::Center),
                    )
                    .padding([Spacing::SM, Spacing::MD])
                    .style(tokens::secondary_button(p))
                    .on_press(UiMessage::CancelLogin),
                ]
                .spacing(Spacing::SM)
                .align_y(Alignment::Center),
            ]
            .spacing(Spacing::MD)
            .into()
        }
        AuthUiStage::ExchangingToken => column![
            Typography::text("Verifying PKCE session…", Typography::TITLE_CARD)
                .color(p.text_primary),
            Typography::text(
                "Exchanging authorization code and loading your Spotify profile.",
                Typography::BODY_SECONDARY,
            )
            .color(p.text_secondary),
            progress_bar(0.0..=100.0, 82.0)
                .length(Length::Fill)
                .girth(Length::Fixed(4.0))
                .style(accent_progress_bar(p, false)),
            row![
                space::horizontal(),
                button(Typography::text("Cancel", Typography::CAPTION).color(p.text_primary))
                    .padding([Spacing::SM, Spacing::BASE])
                    .style(tokens::secondary_button(p))
                    .on_press(UiMessage::CancelLogin),
            ],
        ]
        .spacing(Spacing::MD)
        .into(),
        AuthUiStage::SignedIn => {
            let display_name = state
                .profile
                .as_ref()
                .map(|prof| prof.display_label().to_owned())
                .unwrap_or_else(|| String::from("Spotify Account"));
            let is_premium = state.profile.as_ref().is_some_and(|prof| prof.is_premium());

            let mut col = column![
                row![
                    icons::icon(IconId::CheckCircle, IconSize::XL, p.status_success),
                    Typography::text(
                        format!("Signed in as {display_name}"),
                        Typography::TITLE_CARD
                    )
                    .color(p.text_primary),
                    container(
                        Typography::text(
                            if is_premium { "Premium" } else { "Free" },
                            Typography::MICRO,
                        )
                        .color(if is_premium {
                            p.accent_primary
                        } else {
                            p.status_warning
                        }),
                    )
                    .padding([Spacing::XXS, Spacing::SM])
                    .style(status_pill_container(if is_premium {
                        p.accent_primary
                    } else {
                        p.status_warning
                    })),
                ]
                .spacing(Spacing::SM)
                .align_y(Alignment::Center),
            ]
            .spacing(Spacing::MD);

            if !is_premium {
                col = col.push(
                    container(
                        Typography::text(
                            "Free Spotify account detected — playback requires Spotify Premium. Library browsing remains active.",
                            Typography::CAPTION,
                        )
                        .color(p.status_warning),
                    )
                    .width(Length::Fill)
                    .padding(Spacing::CARD_PADDING)
                    .style(status_callout_container(p, p.status_warning)),
                );
            }

            col.push(row![
                space::horizontal(),
                button(
                    Typography::text("Start Listening", Typography::BODY_PRIMARY)
                        .color(p.text_on_accent),
                )
                .padding([Spacing::SM, Spacing::BASE])
                .style(tokens::primary_accent_button(p))
                .on_press(UiMessage::CloseModal),
            ])
            .into()
        }
        AuthUiStage::Failed(err_msg) => column![
            container(
                row![
                    icons::icon(IconId::AlertCircle, IconSize::MD, p.status_error),
                    column![
                        Typography::text("Sign-In Failed", Typography::BODY_PRIMARY)
                            .color(p.status_error),
                        Typography::text(err_msg.as_str(), Typography::CAPTION)
                            .color(p.text_primary),
                    ]
                    .spacing(Spacing::XXS),
                ]
                .spacing(Spacing::SM)
                .align_y(Alignment::Start),
            )
            .width(Length::Fill)
            .padding(Spacing::CARD_PADDING)
            .style(status_callout_container(p, p.status_error)),
            row![
                button(
                    Typography::text("Edit Client ID", Typography::CAPTION).color(p.text_primary)
                )
                .padding([Spacing::SM, Spacing::MD])
                .style(tokens::secondary_button(p))
                .on_press(UiMessage::OnboardingSetStep(
                    OnboardingStep::RedirectAndClientId,
                )),
                space::horizontal(),
                button(
                    row![
                        icons::icon(IconId::RefreshCw, IconSize::SM, p.text_on_accent),
                        Typography::text("Retry Sign In", Typography::BODY_PRIMARY)
                            .color(p.text_on_accent),
                    ]
                    .spacing(Spacing::XS)
                    .align_y(Alignment::Center),
                )
                .padding([Spacing::SM, Spacing::BASE])
                .style(tokens::primary_accent_button(p))
                .on_press(UiMessage::StartLogin),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(Spacing::MD)
        .into(),
    };

    let body_card = container(stage_card)
        .width(Length::Fill)
        .padding(Spacing::BASE)
        .style(tokens::card_container(p));

    column![client_chip, body_card].spacing(Spacing::MD).into()
}

// ============================================================================
// 2. Settings Modal (Audio, Display & 6-Theme Gallery, Cache, Account & Updates)
// ============================================================================

fn view_settings_modal<'a>(state: &'a UiState, p: &'static ThemePalette) -> Element<'a, UiMessage> {
    let header = row![
        icons::icon(IconId::Settings, IconSize::MD, p.accent_primary),
        Typography::text("Settings", Typography::TITLE_SECTION).color(p.text_primary),
        space::horizontal(),
        button(icons::icon(IconId::X, IconSize::SM, p.text_secondary))
            .padding(Spacing::SM)
            .style(tokens::ghost_icon_button(p))
            .on_press(UiMessage::CloseModal),
    ]
    .spacing(Spacing::SM)
    .align_y(Alignment::Center);

    let tab_bar = container(
        row![
            settings_tab_btn(
                p,
                "Audio Engine",
                SettingsTab::AudioEngine,
                state.settings_tab
            ),
            settings_tab_btn(
                p,
                "Display & Themes",
                SettingsTab::DisplayPerf,
                state.settings_tab,
            ),
            settings_tab_btn(p, "Cache", SettingsTab::Cache, state.settings_tab),
            settings_tab_btn(
                p,
                "Account & Updates",
                SettingsTab::Account,
                state.settings_tab,
            ),
        ]
        .spacing(Spacing::XS),
    )
    .width(Length::Fill)
    .padding(Spacing::XS)
    .style(tokens::card_container(p));

    let tab_body: Element<'a, UiMessage> = match state.settings_tab {
        SettingsTab::AudioEngine => view_settings_audio_tab(state, p),
        SettingsTab::DisplayPerf => view_settings_display_tab(state, p),
        SettingsTab::Cache => view_settings_cache_tab(state, p),
        SettingsTab::Account => view_settings_account_tab(state, p),
    };

    let max_body_height = (state.window_height - 230.0).clamp(260.0, 460.0);
    let body_scroll = scrollable(tab_body)
        .width(Length::Fill)
        .height(Length::Fixed(max_body_height))
        .style(tokens::thin_scrollable(p));

    let footer = row![
        Typography::text("Changes save automatically.", Typography::CAPTION).color(p.text_muted),
        space::horizontal(),
        button(Typography::text("Done", Typography::BODY_PRIMARY).color(p.text_on_accent))
            .padding([Spacing::SM, Spacing::LG])
            .style(tokens::primary_accent_button(p))
            .on_press(UiMessage::CloseModal),
    ]
    .align_y(Alignment::Center);

    let mut layout_col = column![header, tab_bar].spacing(Spacing::BASE);

    if state.settings_tab != SettingsTab::Account
        && let Some(banner) = view_update_shortcut_banner(&state.update_status, p)
    {
        layout_col = layout_col.push(banner);
    }

    layout_col = layout_col
        .push(body_scroll)
        .push(subtle_divider(p))
        .push(footer)
        .width(Length::Fill);

    container(layout_col)
        .width(Length::Fixed(Layout::MODAL_WIDTH_MD))
        .padding(Spacing::MODAL_PADDING)
        .style(tokens::overlay_modal_container(p))
        .into()
}

fn view_update_shortcut_banner<'a>(
    status: &'a UpdateStatus,
    p: &'static ThemePalette,
) -> Option<Element<'a, UiMessage>> {
    let (label, action_text) = match status {
        UpdateStatus::Available(info) => (
            format!("Sourcetify v{} is available on GitHub.", info.version),
            "View Update",
        ),
        UpdateStatus::ReadyToInstall { info, .. } => (
            format!(
                "Sourcetify v{} is downloaded and ready to install.",
                info.version
            ),
            "Install & Restart",
        ),
        _ => return None,
    };

    Some(
        container(
            row![
                icons::icon(IconId::Download, IconSize::SM, p.accent_primary),
                Typography::text(label, Typography::CAPTION).color(p.text_primary),
                space::horizontal(),
                button(Typography::text(action_text, Typography::CAPTION).color(p.accent_primary))
                    .padding([Spacing::XXS, Spacing::SM])
                    .style(tokens::ghost_icon_button(p))
                    .on_press(UiMessage::SetSettingsTab(SettingsTab::Account)),
            ]
            .spacing(Spacing::SM)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([Spacing::SM, Spacing::MD])
        .style(status_callout_container(p, p.accent_primary))
        .into(),
    )
}

fn settings_tab_btn<'a>(
    p: &'static ThemePalette,
    label: &'static str,
    tab: SettingsTab,
    active_tab: SettingsTab,
) -> Element<'a, UiMessage> {
    let active = tab == active_tab;
    button(
        Typography::text(label, Typography::CAPTION)
            .color(if active {
                p.text_primary
            } else {
                p.text_secondary
            })
            .width(Length::Fill)
            .align_x(Alignment::Center),
    )
    .width(Length::FillPortion(1))
    .padding([Spacing::SM, Spacing::XS])
    .style(tokens::nav_item_button(p, active))
    .on_press(UiMessage::SetSettingsTab(tab))
    .into()
}

fn view_settings_audio_tab<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
) -> Element<'a, UiMessage> {
    let selected_backend = state.settings.preferred_backend;

    let backend_cards = column![
        Typography::text("Playback Backend", Typography::BODY_PRIMARY).color(p.text_primary),
        backend_option_card(
            p,
            AudioBackendKind::Auto,
            selected_backend == AudioBackendKind::Auto,
            "Auto (Recommended)",
            Some(("Recommended", false)),
            "Uses native Rust librespot (WASAPI) when available and automatically falls back to Spotify Connect on PlayPlay DRM.",
        ),
        backend_option_card(
            p,
            AudioBackendKind::LibrespotNative,
            selected_backend == AudioBackendKind::LibrespotNative,
            "Native WASAPI (librespot)",
            None,
            "Direct local Rust audio pipeline with low latency (up to OGG 320k). Falls back to Connect if native-librespot feature is disabled.",
        ),
        backend_option_card(
            p,
            AudioBackendKind::SpotifyConnect,
            selected_backend == AudioBackendKind::SpotifyConnect,
            "Spotify Connect",
            Some(("Connect", true)),
            "Controls playback on official Spotify Desktop, speakers, or lossless FLAC Connect targets.",
        ),
    ]
    .spacing(Spacing::SM);

    // Output Device selector (WASAPI)
    let device_options = vec![String::from("System Default")];
    let selected_device = state
        .settings
        .output_device
        .clone()
        .unwrap_or_else(|| String::from("System Default"));
    let settings_for_device = state.settings.clone();
    let is_connect_only = selected_backend == AudioBackendKind::SpotifyConnect;

    let device_picker = pick_list(device_options, Some(selected_device), move |choice| {
        let mut next = settings_for_device.clone();
        next.output_device = if choice == "System Default" {
            None
        } else {
            Some(choice)
        };
        UiMessage::UpdateSettings(next)
    })
    .text_size(Typography::BODY_SECONDARY.size)
    .padding([Spacing::SM, Spacing::MD])
    .width(Length::Fixed(210.0))
    .style(themed_pick_list(p));

    let device_card = container(
        column![
            row![
                column![
                    Typography::text("WASAPI Output Device", Typography::BODY_PRIMARY).color(
                        if is_connect_only {
                            p.text_muted
                        } else {
                            p.text_primary
                        },
                    ),
                    Typography::text(
                        if is_connect_only {
                            "Managed by your active Spotify Connect device"
                        } else {
                            "Windows audio endpoint for native playback"
                        },
                        Typography::CAPTION,
                    )
                    .color(p.text_muted),
                ]
                .spacing(Spacing::XXS),
                space::horizontal(),
                device_picker,
            ]
            .spacing(Spacing::MD)
            .align_y(Alignment::Center),
        ]
        .spacing(Spacing::XS),
    )
    .width(Length::Fill)
    .padding(Spacing::BASE)
    .style(tokens::card_container(p));

    // Audio Quality pills
    let quality = state.settings.audio_quality;
    let quality_pills = row![
        quality_pill(
            p,
            AudioQuality::Low96,
            "OGG 96k",
            quality == AudioQuality::Low96,
        ),
        quality_pill(
            p,
            AudioQuality::Normal160,
            "OGG 160k",
            quality == AudioQuality::Normal160,
        ),
        quality_pill(
            p,
            AudioQuality::High320,
            "OGG 320k",
            quality == AudioQuality::High320,
        ),
        quality_pill(
            p,
            AudioQuality::LosslessFlac,
            "FLAC Lossless",
            quality == AudioQuality::LosslessFlac,
        ),
    ]
    .spacing(Spacing::SM);

    let mut quality_col = column![
        Typography::text("Audio Quality / Bitrate", Typography::BODY_PRIMARY).color(p.text_primary),
        quality_pills,
    ]
    .spacing(Spacing::SM);

    if quality == AudioQuality::LosslessFlac
        && selected_backend == AudioBackendKind::LibrespotNative
    {
        quality_col = quality_col.push(
            Typography::text(
                "Note: Native librespot streams up to 320 kbps Ogg Vorbis; Lossless FLAC requires Spotify Connect.",
                Typography::CAPTION,
            )
            .color(p.status_info),
        );
    }

    let quality_card = container(quality_col)
        .width(Length::Fill)
        .padding(Spacing::BASE)
        .style(tokens::card_container(p));

    // Volume Normalization toggle
    let settings_for_norm = state.settings.clone();
    let norm_card = settings_toggle_card(
        p,
        "ReplayGain Volume Normalization",
        "Equalize perceived loudness across tracks and albums during native playback.",
        state.settings.volume_normalization,
        move |checked| {
            let mut next = settings_for_norm.clone();
            next.volume_normalization = checked;
            UiMessage::UpdateSettings(next)
        },
    );

    let smtc_card = container(
        row![
            icons::icon(IconId::Waveform, IconSize::MD, p.accent_primary),
            column![
                row![
                    Typography::text("Windows Media Keys (SMTC)", Typography::BODY_PRIMARY)
                        .color(p.text_primary),
                    container(
                        Typography::text("Integrated", Typography::MICRO).color(p.accent_primary),
                    )
                    .padding([Spacing::XXS, Spacing::SM])
                    .style(tokens::pill_accent_container(p)),
                ]
                .spacing(Spacing::SM)
                .align_y(Alignment::Center),
                Typography::text(
                    "Syncs track metadata and routes hardware Play/Pause, Next, Previous, and Seek keys via Windows System Media Transport Controls.",
                    Typography::CAPTION,
                )
                .color(p.text_secondary),
            ]
            .spacing(Spacing::XXS),
        ]
        .spacing(Spacing::MD)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding(Spacing::BASE)
    .style(tokens::card_container(p));

    column![
        backend_cards,
        device_card,
        quality_card,
        norm_card,
        smtc_card
    ]
    .spacing(Spacing::MD)
    .padding(Padding {
        right: Spacing::SM,
        ..Padding::ZERO
    })
    .into()
}

fn backend_option_card<'a>(
    p: &'static ThemePalette,
    kind: AudioBackendKind,
    selected: bool,
    title: &'static str,
    badge: Option<(&'static str, bool)>,
    description: &'static str,
) -> Element<'a, UiMessage> {
    let mut top = row![
        icons::icon(
            if selected {
                IconId::CheckCircle
            } else {
                IconId::Waveform
            },
            IconSize::MD,
            if selected {
                p.accent_primary
            } else {
                p.text_muted
            },
        ),
        Typography::text(title, Typography::BODY_PRIMARY).color(p.text_primary),
    ]
    .spacing(Spacing::SM)
    .align_y(Alignment::Center);

    if let Some((badge_text, is_connect)) = badge {
        top = top.push(
            container(
                Typography::text(badge_text, Typography::MICRO).color(if is_connect {
                    p.connect_blue
                } else {
                    p.accent_primary
                }),
            )
            .padding([Spacing::XXS, Spacing::SM])
            .style(status_pill_container(if is_connect {
                p.connect_blue
            } else {
                p.accent_primary
            })),
        );
    }

    let content = column![
        top,
        Typography::text(description, Typography::CAPTION).color(p.text_secondary),
    ]
    .spacing(Spacing::XS);

    button(content)
        .width(Length::Fill)
        .padding(Spacing::MD)
        .style(selectable_card_button(p, selected))
        .on_press(UiMessage::SetAudioBackend(kind))
        .into()
}

fn quality_pill<'a>(
    p: &'static ThemePalette,
    quality: AudioQuality,
    label: &'static str,
    active: bool,
) -> Element<'a, UiMessage> {
    button(
        Typography::text(label, Typography::CAPTION).color(if active {
            p.accent_primary
        } else {
            p.text_secondary
        }),
    )
    .padding([Spacing::XS, Spacing::MD])
    .style(tokens::pill_filter_button(p, active))
    .on_press(UiMessage::SetAudioQuality(quality))
    .into()
}

fn view_settings_display_tab<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
) -> Element<'a, UiMessage> {
    // 6-Theme Gallery (3 rows of 2 cards)
    let mut theme_rows = column![].spacing(Spacing::SM);
    for pair in themes::ALL_THEMES.chunks(2) {
        let mut r = row![].spacing(Spacing::SM);
        for &theme_id in pair {
            r = r.push(view_theme_card(
                p,
                theme_id,
                state.settings.theme == theme_id,
            ));
        }
        theme_rows = theme_rows.push(r);
    }

    let theme_gallery = column![
        row![
            Typography::text("Color Theme", Typography::BODY_PRIMARY).color(p.text_primary),
            space::horizontal(),
            Typography::text("6 WCAG-AA presets", Typography::CAPTION).color(p.text_muted),
        ]
        .align_y(Alignment::Center),
        theme_rows,
    ]
    .spacing(Spacing::SM);

    let settings_120 = state.settings.clone();
    let refresh_card = settings_toggle_card(
        p,
        "120Hz / VSync Frame Pacing",
        "Targets locked 120 FPS (8.33 ms budget) when scrolling, scrubbing, or animating; drops to 0% GPU when idle.",
        state.settings.target_120hz,
        move |checked| {
            let mut next = settings_120.clone();
            next.target_120hz = checked;
            UiMessage::UpdateSettings(next)
        },
    );

    let settings_hud = state.settings.clone();
    let hud_card = settings_toggle_card(
        p,
        "Show FPS & RAM Performance HUD",
        "Displays live FPS, frame time (ms), and process telemetry in the top bar (Ctrl+Shift+D).",
        state.settings.show_fps_hud,
        move |checked| {
            let mut next = settings_hud.clone();
            next.show_fps_hud = checked;
            UiMessage::UpdateSettings(next)
        },
    );

    let settings_motion = state.settings.clone();
    let motion_card = settings_toggle_card(
        p,
        "Reduced Motion",
        "Snaps 120Hz spring transitions immediately without fade or slide interpolation.",
        state.settings.reduced_motion,
        move |checked| {
            let mut next = settings_motion.clone();
            next.reduced_motion = checked;
            UiMessage::UpdateSettings(next)
        },
    );

    let pacing_badge = container(
        row![
            icons::icon(IconId::Waveform, IconSize::SM, p.accent_primary),
            Typography::text(
                if state.settings.target_120hz {
                    "Frame Budget Target: 120 Hz · 8.33 ms"
                } else {
                    "Frame Budget Target: 60 Hz · 16.67 ms"
                },
                Typography::MONO_HUD,
            )
            .color(p.text_secondary),
            space::horizontal(),
            Typography::text(state.fps.hud_label.as_str(), Typography::MONO_HUD)
                .color(p.text_muted),
        ]
        .spacing(Spacing::SM)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding(Spacing::MD)
    .style(tokens::badge_hud_container(p));

    column![
        theme_gallery,
        refresh_card,
        hud_card,
        motion_card,
        pacing_badge,
    ]
    .spacing(Spacing::MD)
    .padding(Padding {
        right: Spacing::SM,
        ..Padding::ZERO
    })
    .into()
}

fn view_theme_card<'a>(
    p: &'static ThemePalette,
    theme_id: ThemeId,
    selected: bool,
) -> Element<'a, UiMessage> {
    let meta = themes::theme_info(theme_id);

    let swatches = row![
        swatch_dot(p, meta.swatches[0]),
        swatch_dot(p, meta.swatches[1]),
        swatch_dot(p, meta.swatches[2]),
    ]
    .spacing(Spacing::XS)
    .align_y(Alignment::Center);

    let mut top_row = row![swatches, space::horizontal(),].align_y(Alignment::Center);

    if meta.is_light {
        top_row = top_row.push(
            container(Typography::text("Light", Typography::MICRO).color(p.text_secondary))
                .padding([Spacing::XXS, Spacing::XS])
                .style(tokens::badge_hud_container(p)),
        );
    }

    if selected {
        top_row = top_row.push(icons::icon(
            IconId::CheckCircle,
            IconSize::SM,
            p.accent_primary,
        ));
    }

    let content = column![
        top_row.spacing(Spacing::XS),
        Typography::text(meta.name, Typography::BODY_PRIMARY).color(p.text_primary),
        Typography::text(meta.description, Typography::CAPTION).color(p.text_muted),
    ]
    .spacing(Spacing::XS);

    button(content)
        .width(Length::FillPortion(1))
        .padding(Spacing::MD)
        .style(selectable_card_button(p, selected))
        .on_press(UiMessage::SetTheme(theme_id))
        .into()
}

fn swatch_dot<'a>(p: &'static ThemePalette, color: Color) -> Element<'a, UiMessage> {
    container(
        space()
            .width(Length::Fixed(14.0))
            .height(Length::Fixed(14.0)),
    )
    .width(Length::Fixed(14.0))
    .height(Length::Fixed(14.0))
    .style(move |_theme| container::Style {
        background: Some(Background::Color(color)),
        text_color: None,
        border: Radius::border(p.border_strong, 1.0, Radius::PILL),
        shadow: Elevation::NONE,
        snap: true,
    })
    .into()
}

fn view_settings_cache_tab<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
) -> Element<'a, UiMessage> {
    let used_mb = state.cache_size_bytes as f32 / (1024.0 * 1024.0);
    let max_mb = state.settings.max_cache_mb.max(1) as f32;
    let pct = ((used_mb / max_mb) * 100.0).clamp(0.0, 100.0);
    let near_full = pct >= 90.0;

    let usage_card = container(
        column![
            row![
                Typography::text("Disk Cache Footprint", Typography::BODY_PRIMARY)
                    .color(p.text_primary),
                space::horizontal(),
                Typography::text(
                    format!("{used_mb:.1} MB / {} MB", state.settings.max_cache_mb),
                    Typography::MONO_HUD,
                )
                .color(if near_full {
                    p.status_warning
                } else {
                    p.text_secondary
                }),
            ]
            .align_y(Alignment::Center),
            progress_bar(0.0..=100.0, pct)
                .length(Length::Fill)
                .girth(Length::Fixed(6.0))
                .style(accent_progress_bar(p, near_full)),
            Typography::text(
                "Includes local SQLite metadata (WAL mode) and decoded album artwork cache.",
                Typography::CAPTION,
            )
            .color(p.text_muted),
        ]
        .spacing(Spacing::SM),
    )
    .width(Length::Fill)
    .padding(Spacing::BASE)
    .style(tokens::card_container(p));

    let limits: [u64; 6] = [128, 256, 512, 1024, 2048, 4096];
    let mut limit_row = row![].spacing(Spacing::SM);
    for limit_mb in limits {
        let active = state.settings.max_cache_mb == limit_mb;
        let mut next = state.settings.clone();
        next.max_cache_mb = limit_mb;
        let label = if limit_mb >= 1024 {
            format!("{} GB", limit_mb / 1024)
        } else {
            format!("{limit_mb} MB")
        };
        limit_row = limit_row.push(
            button(
                Typography::text(label, Typography::MONO_HUD).color(if active {
                    p.accent_primary
                } else {
                    p.text_secondary
                }),
            )
            .padding([Spacing::XS, Spacing::MD])
            .style(tokens::pill_filter_button(p, active))
            .on_press(UiMessage::UpdateSettings(next)),
        );
    }

    let limit_card = container(
        column![
            Typography::text("Maximum Disk Cache Size", Typography::BODY_PRIMARY)
                .color(p.text_primary),
            limit_row,
        ]
        .spacing(Spacing::SM),
    )
    .width(Length::Fill)
    .padding(Spacing::BASE)
    .style(tokens::card_container(p));

    let mut clear_btn = button(
        row![
            icons::icon(IconId::Trash, IconSize::SM, p.status_error),
            Typography::text(
                if state.clearing_cache {
                    "Clearing Cache…"
                } else {
                    "Clear Artwork & Metadata Cache"
                },
                Typography::CAPTION,
            )
            .color(p.status_error),
        ]
        .spacing(Spacing::SM)
        .align_y(Alignment::Center),
    )
    .padding([Spacing::SM, Spacing::BASE])
    .style(tokens::danger_button(p));

    if !state.clearing_cache {
        clear_btn = clear_btn.on_press(UiMessage::ClearCache);
    }

    let clear_card = container(
        column![
            Typography::text("Reset Cached Data", Typography::BODY_PRIMARY).color(p.text_primary),
            Typography::text(
                "Removes cached artwork images and SQLite snapshots. Your Spotify login and settings are preserved.",
                Typography::CAPTION,
            )
            .color(p.text_secondary),
            row![space::horizontal(), clear_btn],
        ]
        .spacing(Spacing::SM),
    )
    .width(Length::Fill)
    .padding(Spacing::BASE)
    .style(tokens::card_container(p));

    column![usage_card, limit_card, clear_card]
        .spacing(Spacing::MD)
        .padding(Padding {
            right: Spacing::SM,
            ..Padding::ZERO
        })
        .into()
}

fn view_settings_account_tab<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
) -> Element<'a, UiMessage> {
    let profile_card: Element<'a, UiMessage> = if let Some(profile) = state.profile.as_ref() {
        let is_premium = profile.is_premium();
        container(
            row![
                container(icons::icon(IconId::User, IconSize::LG, p.text_primary))
                    .width(Length::Fixed(40.0))
                    .height(Length::Fixed(40.0))
                    .center_x(Length::Fixed(40.0))
                    .center_y(Length::Fixed(40.0))
                    .style(tokens::pill_neutral_container(p)),
                column![
                    row![
                        Typography::text(profile.display_label(), Typography::TITLE_CARD)
                            .color(p.text_primary),
                        container(
                            Typography::text(
                                if is_premium { "Premium" } else { "Free" },
                                Typography::MICRO,
                            )
                            .color(if is_premium {
                                p.accent_primary
                            } else {
                                p.status_warning
                            }),
                        )
                        .padding([Spacing::XXS, Spacing::SM])
                        .style(status_pill_container(if is_premium {
                            p.accent_primary
                        } else {
                            p.status_warning
                        })),
                    ]
                    .spacing(Spacing::SM)
                    .align_y(Alignment::Center),
                    Typography::text(
                        profile.email.as_deref().unwrap_or(profile.id.as_str()),
                        Typography::CAPTION,
                    )
                    .color(p.text_secondary),
                ]
                .spacing(Spacing::XXS),
                space::horizontal(),
                button(Typography::text("Sign Out", Typography::CAPTION).color(p.status_error))
                    .padding([Spacing::SM, Spacing::MD])
                    .style(tokens::danger_button(p))
                    .on_press(UiMessage::Logout),
            ]
            .spacing(Spacing::MD)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding(Spacing::BASE)
        .style(tokens::card_container(p))
        .into()
    } else {
        container(
            row![
                column![
                    Typography::text("Not Signed In", Typography::TITLE_CARD).color(p.text_primary),
                    Typography::text(
                        "Connect your Spotify account via OAuth2 PKCE.",
                        Typography::CAPTION,
                    )
                    .color(p.text_secondary),
                ]
                .spacing(Spacing::XXS),
                space::horizontal(),
                button(
                    Typography::text("Sign In", Typography::BODY_PRIMARY).color(p.text_on_accent),
                )
                .padding([Spacing::SM, Spacing::BASE])
                .style(tokens::primary_accent_button(p))
                .on_press(UiMessage::TriggerToastAction(ToastAction::OpenLogin)),
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding(Spacing::BASE)
        .style(tokens::card_container(p))
        .into()
    };

    let masked_id = state
        .settings
        .client_id
        .as_deref()
        .map(mask_client_id)
        .unwrap_or_else(|| String::from("Not configured"));

    let byoa_card = container(
        column![
            row![
                column![
                    Typography::text("Spotify BYOA Client ID", Typography::BODY_PRIMARY)
                        .color(p.text_primary),
                    Typography::text(masked_id, Typography::MONO_HUD).color(p.text_secondary),
                ]
                .spacing(Spacing::XXS),
                space::horizontal(),
                button(
                    Typography::text("Update Client ID", Typography::CAPTION).color(p.text_primary),
                )
                .padding([Spacing::SM, Spacing::MD])
                .style(tokens::secondary_button(p))
                .on_press(UiMessage::TriggerToastAction(ToastAction::OpenOnboarding)),
            ]
            .align_y(Alignment::Center),
            Typography::text(
                format!("Redirect URI: {}", state.settings.redirect_uri),
                Typography::MONO_HUD,
            )
            .color(p.text_muted),
        ]
        .spacing(Spacing::SM),
    )
    .width(Length::Fill)
    .padding(Spacing::BASE)
    .style(tokens::card_container(p));

    let updates_card = view_updates_card(state, p);

    column![profile_card, byoa_card, updates_card]
        .spacing(Spacing::MD)
        .padding(Padding {
            right: Spacing::SM,
            ..Padding::ZERO
        })
        .into()
}

fn view_updates_card<'a>(state: &'a UiState, p: &'static ThemePalette) -> Element<'a, UiMessage> {
    let current_ver = env!("CARGO_PKG_VERSION");

    let header_row = row![
        icons::icon(IconId::Download, IconSize::MD, p.accent_primary),
        column![
            row![
                Typography::text("Software Updates", Typography::BODY_PRIMARY)
                    .color(p.text_primary),
                container(
                    Typography::text(format!("v{current_ver}"), Typography::MONO_HUD)
                        .color(p.text_secondary),
                )
                .padding([Spacing::XXS, Spacing::SM])
                .style(tokens::badge_hud_container(p)),
            ]
            .spacing(Spacing::SM)
            .align_y(Alignment::Center),
            Typography::text(
                format!("GitHub repository: {GITHUB_REPO_SLUG}"),
                Typography::CAPTION,
            )
            .color(p.text_muted),
        ]
        .spacing(Spacing::XXS),
        space::horizontal(),
        button(
            row![
                icons::icon(IconId::ExternalLink, IconSize::XS, p.text_secondary),
                Typography::text("Releases", Typography::CAPTION).color(p.text_secondary),
            ]
            .spacing(Spacing::XS)
            .align_y(Alignment::Center),
        )
        .padding([Spacing::XS, Spacing::SM])
        .style(tokens::ghost_icon_button(p))
        .on_press(UiMessage::OpenExternalUrl(String::from(
            GITHUB_RELEASES_URL
        ))),
    ]
    .spacing(Spacing::SM)
    .align_y(Alignment::Center);

    let settings_auto = state.settings.clone();
    let auto_check_row = row![
        Typography::text(
            "Automatically check for updates on startup",
            Typography::CAPTION,
        )
        .color(p.text_secondary),
        space::horizontal(),
        toggler(state.settings.auto_check_updates)
            .on_toggle(move |checked| {
                let mut next = settings_auto.clone();
                next.auto_check_updates = checked;
                UiMessage::UpdateSettings(next)
            })
            .size(20.0)
            .style(accent_toggler(p)),
    ]
    .align_y(Alignment::Center);

    let status_body: Element<'a, UiMessage> = match &state.update_status {
        UpdateStatus::Idle => row![
            Typography::text(
                "Check GitHub Releases for newer builds.",
                Typography::CAPTION
            )
            .color(p.text_muted),
            space::horizontal(),
            button(
                row![
                    icons::icon(IconId::RefreshCw, IconSize::XS, p.text_primary),
                    Typography::text("Check for Updates", Typography::CAPTION)
                        .color(p.text_primary),
                ]
                .spacing(Spacing::XS)
                .align_y(Alignment::Center),
            )
            .padding([Spacing::SM, Spacing::MD])
            .style(tokens::secondary_button(p))
            .on_press(UiMessage::CheckForUpdates),
        ]
        .align_y(Alignment::Center)
        .into(),
        UpdateStatus::Checking => column![
            row![
                icons::icon(IconId::RefreshCw, IconSize::XS, p.accent_primary),
                Typography::text(
                    format!("Checking {GITHUB_REPO_SLUG} for updates…"),
                    Typography::CAPTION,
                )
                .color(p.text_secondary),
            ]
            .spacing(Spacing::XS)
            .align_y(Alignment::Center),
            progress_bar(0.0..=100.0, 45.0)
                .length(Length::Fill)
                .girth(Length::Fixed(4.0))
                .style(accent_progress_bar(p, false)),
        ]
        .spacing(Spacing::SM)
        .into(),
        UpdateStatus::UpToDate { .. } => row![
            icons::icon(IconId::CheckCircle, IconSize::SM, p.status_success),
            Typography::text(
                format!("You're on the latest version (v{current_ver})."),
                Typography::CAPTION,
            )
            .color(p.status_success),
            space::horizontal(),
            button(
                row![
                    icons::icon(IconId::RefreshCw, IconSize::XS, p.text_primary),
                    Typography::text("Check for Updates", Typography::CAPTION)
                        .color(p.text_primary),
                ]
                .spacing(Spacing::XS)
                .align_y(Alignment::Center),
            )
            .padding([Spacing::SM, Spacing::MD])
            .style(tokens::secondary_button(p))
            .on_press(UiMessage::CheckForUpdates),
        ]
        .spacing(Spacing::XS)
        .align_y(Alignment::Center)
        .into(),
        UpdateStatus::Available(info) => view_update_available_block(info, p),
        UpdateStatus::Downloading {
            info,
            progress_percent,
        } => column![
            row![
                Typography::text(
                    format!("Downloading {}…", info.asset_name),
                    Typography::CAPTION,
                )
                .color(p.text_primary),
                space::horizontal(),
                Typography::text(format!("{progress_percent}%"), Typography::MONO_HUD)
                    .color(p.accent_primary),
            ]
            .align_y(Alignment::Center),
            progress_bar(0.0..=100.0, f32::from(*progress_percent))
                .length(Length::Fill)
                .girth(Length::Fixed(6.0))
                .style(accent_progress_bar(p, false)),
        ]
        .spacing(Spacing::SM)
        .into(),
        UpdateStatus::ReadyToInstall {
            info,
            installer_path,
        } => column![
            row![
                icons::icon(IconId::CheckCircle, IconSize::SM, p.status_success),
                Typography::text(
                    format!("Sourcetify v{} is ready to install.", info.version),
                    Typography::BODY_PRIMARY,
                )
                .color(p.status_success),
            ]
            .spacing(Spacing::XS)
            .align_y(Alignment::Center),
            row![
                Typography::text(
                    "Sourcetify will exit briefly while the installer updates your app.",
                    Typography::CAPTION,
                )
                .color(p.text_muted),
                space::horizontal(),
                button(
                    row![
                        icons::icon(IconId::Download, IconSize::SM, p.text_on_accent),
                        Typography::text("Install & Restart", Typography::BODY_PRIMARY)
                            .color(p.text_on_accent),
                    ]
                    .spacing(Spacing::XS)
                    .align_y(Alignment::Center),
                )
                .padding([Spacing::SM, Spacing::BASE])
                .style(tokens::primary_accent_button(p))
                .on_press(UiMessage::InstallUpdate(installer_path.clone())),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(Spacing::SM)
        .into(),
        UpdateStatus::Error(err) => column![
            container(
                row![
                    icons::icon(IconId::AlertCircle, IconSize::SM, p.status_error),
                    Typography::text(err.as_str(), Typography::CAPTION).color(p.status_error),
                ]
                .spacing(Spacing::XS)
                .align_y(Alignment::Start),
            )
            .width(Length::Fill)
            .padding(Spacing::SM)
            .style(status_callout_container(p, p.status_error)),
            row![
                space::horizontal(),
                button(
                    row![
                        icons::icon(IconId::RefreshCw, IconSize::XS, p.text_primary),
                        Typography::text("Check for Updates", Typography::CAPTION)
                            .color(p.text_primary),
                    ]
                    .spacing(Spacing::XS)
                    .align_y(Alignment::Center),
                )
                .padding([Spacing::SM, Spacing::MD])
                .style(tokens::secondary_button(p))
                .on_press(UiMessage::CheckForUpdates),
            ],
        ]
        .spacing(Spacing::SM)
        .into(),
    };

    container(
        column![header_row, auto_check_row, subtle_divider(p), status_body].spacing(Spacing::SM),
    )
    .width(Length::Fill)
    .padding(Spacing::BASE)
    .style(tokens::card_container(p))
    .into()
}

fn view_update_available_block<'a>(
    info: &'a UpdateInfo,
    p: &'static ThemePalette,
) -> Element<'a, UiMessage> {
    let notes = if info.release_notes.trim().is_empty() {
        "No release notes provided."
    } else {
        info.release_notes.trim()
    };

    column![
        row![
            Typography::text(
                format!("v{} — {}", info.version, info.title),
                Typography::BODY_PRIMARY,
            )
            .color(p.accent_primary),
            space::horizontal(),
            Typography::text(
                format_asset_size_mb(info.asset_size_bytes),
                Typography::MONO_HUD,
            )
            .color(p.text_muted),
        ]
        .align_y(Alignment::Center),
        container(
            scrollable(Typography::text(notes, Typography::CAPTION).color(p.text_secondary))
                .width(Length::Fill)
                .height(Length::Fixed(72.0))
                .style(tokens::thin_scrollable(p)),
        )
        .width(Length::Fill)
        .padding(Spacing::SM)
        .style(tokens::badge_hud_container(p)),
        row![
            button(Typography::text("Check Again", Typography::CAPTION).color(p.text_secondary),)
                .padding([Spacing::SM, Spacing::MD])
                .style(tokens::secondary_button(p))
                .on_press(UiMessage::CheckForUpdates),
            space::horizontal(),
            button(
                row![
                    icons::icon(IconId::Download, IconSize::SM, p.text_on_accent),
                    Typography::text("Download Update", Typography::BODY_PRIMARY)
                        .color(p.text_on_accent),
                ]
                .spacing(Spacing::XS)
                .align_y(Alignment::Center),
            )
            .padding([Spacing::SM, Spacing::BASE])
            .style(tokens::primary_accent_button(p))
            .on_press(UiMessage::DownloadUpdate(info.clone())),
        ]
        .align_y(Alignment::Center),
    ]
    .spacing(Spacing::SM)
    .into()
}

fn settings_toggle_card<'a>(
    p: &'static ThemePalette,
    title: &'static str,
    subtitle: &'static str,
    checked: bool,
    on_toggle: impl Fn(bool) -> UiMessage + 'a,
) -> Element<'a, UiMessage> {
    container(
        row![
            column![
                Typography::text(title, Typography::BODY_PRIMARY).color(p.text_primary),
                Typography::text(subtitle, Typography::CAPTION).color(p.text_secondary),
            ]
            .spacing(Spacing::XXS)
            .width(Length::Fill),
            toggler(checked)
                .on_toggle(on_toggle)
                .size(22.0)
                .style(accent_toggler(p)),
        ]
        .spacing(Spacing::BASE)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding(Spacing::BASE)
    .style(tokens::card_container(p))
    .into()
}

// ============================================================================
// 3. Spotify Connect Device Picker Modal
// ============================================================================

fn view_device_picker_modal<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
) -> Element<'a, UiMessage> {
    let header = row![
        icons::icon(IconId::SpeakerConnect, IconSize::MD, p.connect_blue),
        Typography::text("Connect to a Device", Typography::TITLE_SECTION).color(p.text_primary),
        space::horizontal(),
        button(
            row![
                icons::icon(IconId::RefreshCw, IconSize::XS, p.text_primary),
                Typography::text(
                    if state.devices_loading {
                        "Scanning…"
                    } else {
                        "Refresh"
                    },
                    Typography::CAPTION,
                )
                .color(p.text_primary),
            ]
            .spacing(Spacing::XS)
            .align_y(Alignment::Center),
        )
        .padding([Spacing::XS, Spacing::MD])
        .style(tokens::secondary_button(p))
        .on_press(UiMessage::RefreshDevices),
        button(icons::icon(IconId::X, IconSize::SM, p.text_secondary))
            .padding(Spacing::SM)
            .style(tokens::ghost_icon_button(p))
            .on_press(UiMessage::CloseModal),
    ]
    .spacing(Spacing::SM)
    .align_y(Alignment::Center);

    let mut content = column![header].spacing(Spacing::MD);

    if let Some(reason) = state.backend_fallback_reason.as_deref() {
        content = content.push(
            container(
                row![
                    icons::icon(IconId::AlertTriangle, IconSize::MD, p.status_warning),
                    column![
                        Typography::text(
                            "Spotify Connect Fallback Active",
                            Typography::BODY_PRIMARY,
                        )
                        .color(p.status_warning),
                        Typography::text(reason, Typography::CAPTION).color(p.text_secondary),
                    ]
                    .spacing(Spacing::XXS),
                ]
                .spacing(Spacing::SM)
                .align_y(Alignment::Start),
            )
            .width(Length::Fill)
            .padding(Spacing::CARD_PADDING)
            .style(status_callout_container(p, p.status_warning)),
        );
    }

    let list_body: Element<'a, UiMessage> = if state.devices_loading && state.devices.is_empty() {
        container(
            Typography::text(
                "Scanning Spotify Connect devices…",
                Typography::BODY_SECONDARY,
            )
            .color(p.text_secondary),
        )
        .padding(Spacing::LG)
        .width(Length::Fill)
        .align_x(Alignment::Center)
        .into()
    } else if state.devices.is_empty() {
        container(
            column![
                Typography::text("No Active Spotify Connect Devices", Typography::BODY_PRIMARY)
                    .color(p.text_primary),
                Typography::text(
                    "Open the official Spotify app on your PC, phone, or speaker once so Spotify registers it as an available Connect target, then click Refresh.",
                    Typography::CAPTION,
                )
                .color(p.text_secondary),
            ]
            .spacing(Spacing::XS),
        )
        .width(Length::Fill)
        .padding(Spacing::BASE)
        .style(tokens::card_container(p))
        .into()
    } else {
        let mut items = column![].spacing(Spacing::XS);
        for dev in &state.devices {
            items = items.push(view_device_row(p, dev));
        }
        scrollable(items)
            .width(Length::Fill)
            .height(Length::Fixed(240.0))
            .style(tokens::thin_scrollable(p))
            .into()
    };

    content = content.push(list_body);

    let footer = row![
        Typography::text(
            format!("Backend: {}", state.playback.backend.display_label()),
            Typography::MONO_HUD,
        )
        .color(p.text_muted),
        space::horizontal(),
        button(Typography::text("Audio Settings", Typography::CAPTION).color(p.accent_primary))
            .padding([Spacing::XS, Spacing::SM])
            .style(tokens::ghost_icon_button(p))
            .on_press(UiMessage::TriggerToastAction(
                ToastAction::OpenAudioSettings
            )),
    ]
    .align_y(Alignment::Center);

    content = content.push(subtle_divider(p)).push(footer);

    container(content)
        .width(Length::Fixed(Layout::MODAL_WIDTH_SM))
        .padding(Spacing::MODAL_PADDING)
        .style(tokens::overlay_modal_container(p))
        .into()
}

fn view_device_row<'a>(p: &'static ThemePalette, device: &'a DeviceInfo) -> Element<'a, UiMessage> {
    let icon_color = if device.is_active {
        p.connect_blue
    } else {
        p.text_secondary
    };

    let vol_text = device
        .volume_percent
        .map(|v| format!("{v}%"))
        .unwrap_or_default();

    let row_content = row![
        icons::icon(IconId::SpeakerConnect, IconSize::MD, icon_color),
        column![
            Typography::text(device.name.as_str(), Typography::BODY_PRIMARY).color(
                if device.is_active {
                    p.connect_blue
                } else {
                    p.text_primary
                },
            ),
            Typography::text(
                if device.is_restricted {
                    "Restricted device"
                } else if device.is_active {
                    "Active device"
                } else {
                    "Available"
                },
                Typography::CAPTION,
            )
            .color(p.text_muted),
        ]
        .spacing(Spacing::XXS),
        space::horizontal(),
        Typography::text(vol_text, Typography::MONO_HUD).color(p.text_muted),
    ]
    .spacing(Spacing::MD)
    .align_y(Alignment::Center);

    let mut btn = button(row_content)
        .width(Length::Fill)
        .padding([Spacing::SM, Spacing::MD])
        .style(tokens::list_item_button(p, device.is_active));

    if !device.is_restricted {
        btn = btn.on_press(UiMessage::TransferPlayback(device.id.clone()));
    }

    btn.into()
}

// ============================================================================
// 4. Command Palette (Ctrl+K)
// ============================================================================

fn view_command_palette<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
) -> Element<'a, UiMessage> {
    let matches = filter_palette_commands(&state.command_palette_query);

    let clamped_selected = if matches.is_empty() {
        0
    } else {
        state.command_palette_selected.min(matches.len() - 1)
    };

    let search_bar = row![
        icons::icon(IconId::Command, IconSize::MD, p.accent_primary),
        text_input(
            "Run command or type > (e.g. >theme, >update, >demo, >hud)...",
            &state.command_palette_query,
        )
        .id(command_palette_input_id())
        .font(Fonts::UI_SANS)
        .size(Typography::TITLE_CARD.size)
        .padding(Spacing::SM)
        .style(tokens::dark_text_input(p))
        .on_input(UiMessage::CommandPaletteQueryChanged)
        .on_submit(UiMessage::CommandPaletteExecute(clamped_selected)),
        keycap(p, "Esc"),
    ]
    .spacing(Spacing::MD)
    .align_y(Alignment::Center);

    let list_body: Element<'a, UiMessage> = if matches.is_empty() {
        container(
            column![
                Typography::text("No matching commands", Typography::BODY_PRIMARY)
                    .color(p.text_primary),
                Typography::text(
                    "Press Ctrl+L for full Spotify catalog & library search.",
                    Typography::CAPTION,
                )
                .color(p.text_muted),
            ]
            .spacing(Spacing::XXS),
        )
        .width(Length::Fill)
        .padding(Spacing::BASE)
        .into()
    } else {
        let mut rows = column![].spacing(Spacing::XXS);
        for (visible_idx, (_cmd_idx, cmd)) in matches.iter().enumerate() {
            let is_selected = visible_idx == clamped_selected;
            let mut item_row = row![
                icons::icon(
                    cmd.icon,
                    IconSize::MD,
                    if is_selected {
                        p.accent_primary
                    } else {
                        p.text_secondary
                    },
                ),
                column![
                    Typography::text(cmd.label, Typography::BODY_PRIMARY).color(p.text_primary),
                    Typography::text(cmd.subtitle, Typography::CAPTION).color(p.text_muted),
                ]
                .spacing(Spacing::XXS),
                space::horizontal(),
            ]
            .spacing(Spacing::MD)
            .align_y(Alignment::Center);

            if !cmd.shortcut.is_empty() {
                item_row = item_row.push(keycap(p, cmd.shortcut));
            }

            rows = rows.push(
                button(item_row)
                    .width(Length::Fill)
                    .height(Length::Fixed(Layout::SIDEBAR_PLAYLIST_ROW_HEIGHT))
                    .padding([Spacing::XS, Spacing::MD])
                    .style(tokens::list_item_button(p, is_selected))
                    .on_press(UiMessage::CommandPaletteExecute(visible_idx)),
            );
        }

        let visible_rows = matches.len().min(8) as f32;
        scrollable(rows)
            .width(Length::Fill)
            .height(Length::Fixed(
                visible_rows * Layout::SIDEBAR_PLAYLIST_ROW_HEIGHT + Spacing::SM,
            ))
            .style(tokens::thin_scrollable(p))
            .into()
    };

    let footer = row![
        Typography::text(
            "Up/Down to navigate · Enter to execute · Esc to close",
            Typography::CAPTION,
        )
        .color(p.text_muted),
        space::horizontal(),
        Typography::text(format!("{} actions", matches.len()), Typography::MONO_HUD)
            .color(p.text_muted),
    ]
    .align_y(Alignment::Center);

    container(
        column![
            search_bar,
            subtle_divider(p),
            list_body,
            subtle_divider(p),
            footer,
        ]
        .spacing(Spacing::MD)
        .width(Length::Fill),
    )
    .width(Length::Fixed(Layout::COMMAND_PALETTE_WIDTH))
    .padding(Spacing::BASE)
    .style(tokens::overlay_modal_container(p))
    .into()
}

// ============================================================================
// 5. Right-Click Context Menus (L5c)
// ============================================================================

fn view_context_menu<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    menu: &'a ContextMenuState,
) -> Element<'a, UiMessage> {
    let items: Vec<Element<'a, UiMessage>> = match &menu.target {
        ContextMenuTarget::Track(track) => {
            let is_saved = state.saved_track_ids.contains(&track.id);
            let mut list = vec![
                context_menu_item(
                    p,
                    IconId::Play,
                    "Play Now",
                    Some("Enter"),
                    UiMessage::PlayTrack {
                        track: track.clone(),
                        context_uri: None,
                    },
                ),
                context_menu_item(
                    p,
                    IconId::QueueList,
                    "Add to Queue",
                    Some("Q"),
                    UiMessage::AddToQueue(track.clone()),
                ),
                context_menu_item(
                    p,
                    if is_saved {
                        IconId::HeartFilled
                    } else {
                        IconId::HeartOutline
                    },
                    if is_saved {
                        "Remove from Liked Songs"
                    } else {
                        "Save to Liked Songs"
                    },
                    Some("L"),
                    UiMessage::ToggleTrackSaved(track.id.clone()),
                ),
                subtle_divider(p),
            ];

            if let Some(album) = track.album.as_ref() {
                list.push(context_menu_item(
                    p,
                    IconId::Library,
                    "Go to Album",
                    None,
                    UiMessage::Navigate(crate::state::Route::Album(album.id.clone())),
                ));
            }
            if let Some(artist) = track.artists.first() {
                list.push(context_menu_item(
                    p,
                    IconId::User,
                    "Go to Artist",
                    None,
                    UiMessage::Navigate(crate::state::Route::Artist(artist.id.clone())),
                ));
            }
            list.push(subtle_divider(p));
            list.push(context_menu_item(
                p,
                IconId::Copy,
                "Copy Spotify Link",
                None,
                UiMessage::CopyText {
                    text: format!("https://open.spotify.com/track/{}", track.id),
                    label: String::from("Track link"),
                },
            ));
            list.push(context_menu_item(
                p,
                IconId::Copy,
                "Copy Spotify URI",
                None,
                UiMessage::CopyText {
                    text: track.uri.clone(),
                    label: String::from("Track URI"),
                },
            ));
            list
        }
        ContextMenuTarget::Playlist(pl) => {
            let is_pinned = state.settings.pinned_playlist_ids.contains(&pl.id);
            vec![
                context_menu_item(
                    p,
                    IconId::Play,
                    "Play Playlist",
                    None,
                    UiMessage::PlayContext {
                        context_uri: pl.uri.clone(),
                        offset_index: None,
                    },
                ),
                context_menu_item(
                    p,
                    IconId::Pin,
                    if is_pinned {
                        "Unpin from Sidebar"
                    } else {
                        "Pin to Sidebar"
                    },
                    None,
                    UiMessage::TogglePinPlaylist(pl.id.clone()),
                ),
                subtle_divider(p),
                context_menu_item(
                    p,
                    IconId::Copy,
                    "Copy Spotify Link",
                    None,
                    UiMessage::CopyText {
                        text: format!("https://open.spotify.com/playlist/{}", pl.id),
                        label: String::from("Playlist link"),
                    },
                ),
            ]
        }
        ContextMenuTarget::Album(album) => {
            vec![
                context_menu_item(
                    p,
                    IconId::Play,
                    "Play Album",
                    None,
                    UiMessage::PlayContext {
                        context_uri: album.uri.clone(),
                        offset_index: None,
                    },
                ),
                context_menu_item(
                    p,
                    IconId::Library,
                    "Open Album",
                    None,
                    UiMessage::Navigate(crate::state::Route::Album(album.id.clone())),
                ),
                subtle_divider(p),
                context_menu_item(
                    p,
                    IconId::Copy,
                    "Copy Spotify Link",
                    None,
                    UiMessage::CopyText {
                        text: format!("https://open.spotify.com/album/{}", album.id),
                        label: String::from("Album link"),
                    },
                ),
            ]
        }
    };

    let estimated_height = (items.len() as f32) * 34.0 + Spacing::SM * 2.0;
    let clamped_x = menu
        .x
        .min((state.window_width - CONTEXT_MENU_WIDTH - Spacing::SM).max(Spacing::SM))
        .max(Spacing::SM);
    let clamped_y = menu
        .y
        .min((state.window_height - estimated_height - Spacing::SM).max(Spacing::SM))
        .max(Spacing::SM);

    let menu_card = container(column(items).spacing(Spacing::XXS))
        .width(Length::Fixed(CONTEXT_MENU_WIDTH))
        .padding(Spacing::XS)
        .style(tokens::overlay_popover_container(p));

    let positioned = container(opaque(menu_card))
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: clamped_y,
            left: clamped_x,
            right: 0.0,
            bottom: 0.0,
        });

    mouse_area(positioned)
        .on_press(UiMessage::CloseContextMenu)
        .on_right_press(UiMessage::CloseContextMenu)
        .into()
}

fn context_menu_item<'a>(
    p: &'static ThemePalette,
    icon: IconId,
    label: &'static str,
    shortcut: Option<&'static str>,
    msg: UiMessage,
) -> Element<'a, UiMessage> {
    let mut row_el = row![
        icons::icon(icon, IconSize::SM, p.text_secondary),
        Typography::text(label, Typography::BODY_SECONDARY).color(p.text_primary),
        space::horizontal(),
    ]
    .spacing(Spacing::MD)
    .align_y(Alignment::Center);

    if let Some(hint) = shortcut {
        row_el = row_el.push(Typography::text(hint, Typography::MICRO).color(p.text_muted));
    }

    button(row_el)
        .width(Length::Fill)
        .height(Length::Fixed(34.0))
        .padding([Spacing::XS, Spacing::MD])
        .style(tokens::list_item_button(p, false))
        .on_press(msg)
        .into()
}

// ============================================================================
// 6. Keyboard Shortcuts Cheat Sheet Modal (F1 / Ctrl+/ / ?)
// ============================================================================

fn view_shortcuts_modal<'a>(p: &'static ThemePalette) -> Element<'a, UiMessage> {
    let header = row![
        icons::icon(IconId::Command, IconSize::MD, p.accent_primary),
        Typography::text("Keyboard Shortcuts", Typography::TITLE_SECTION).color(p.text_primary),
        space::horizontal(),
        button(icons::icon(IconId::X, IconSize::SM, p.text_secondary))
            .padding(Spacing::SM)
            .style(tokens::ghost_icon_button(p))
            .on_press(UiMessage::CloseModal),
    ]
    .spacing(Spacing::SM)
    .align_y(Alignment::Center);

    let left_col = column![
        shortcut_group(
            p,
            "Playback",
            &[
                ("Space", "Play / Pause"),
                ("Ctrl+Right", "Next Track"),
                ("Ctrl+Left", "Previous Track"),
                ("Ctrl+Up / Down", "Volume ±5%"),
                ("M", "Toggle Mute"),
                ("S", "Toggle Shuffle"),
                ("R", "Cycle Repeat (Off/Context/Track)"),
                ("L", "Save / Remove Current Track"),
            ],
        ),
        shortcut_group(
            p,
            "Track Lists & Menus",
            &[
                ("Up / Down", "Move Row Selection"),
                ("Enter", "Play Selected Track"),
                ("Q", "Add Selected Track to Queue"),
                ("Shift+F10", "Open Context Menu"),
            ],
        ),
    ]
    .spacing(Spacing::BASE)
    .width(Length::FillPortion(1));

    let right_col = column![
        shortcut_group(
            p,
            "Navigation & Shell",
            &[
                ("Ctrl+K", "Command Palette"),
                ("Ctrl+L or /", "Focus Search"),
                ("Ctrl+F", "Filter Current List"),
                ("Alt+Left / Right", "History Back / Forward"),
                ("Ctrl+B", "Toggle Left Sidebar"),
                ("Ctrl+Shift+Q / Ctrl+J", "Toggle Queue Drawer"),
                ("Ctrl+Shift+L", "Toggle Lyrics Drawer"),
                ("Ctrl+,", "Open Settings"),
            ],
        ),
        shortcut_group(
            p,
            "Overlays & Diagnostics",
            &[
                ("Esc", "Close Active Modal / Menu"),
                ("F1 / Ctrl+/ / ?", "Shortcuts Cheat Sheet"),
                ("Ctrl+Shift+D", "Toggle FPS & RAM Debug HUD"),
            ],
        ),
    ]
    .spacing(Spacing::BASE)
    .width(Length::FillPortion(1));

    let grid = row![left_col, right_col].spacing(Spacing::LG);

    container(
        column![
            header,
            subtle_divider(p),
            grid,
            Typography::text(
                "Single-key shortcuts (Space, M, S, R, L, Q, /) automatically pause while typing in text inputs.",
                Typography::CAPTION,
            )
            .color(p.text_muted),
        ]
        .spacing(Spacing::BASE)
        .width(Length::Fill),
    )
    .width(Length::Fixed(Layout::MODAL_WIDTH_MD))
    .padding(Spacing::MODAL_PADDING)
    .style(tokens::overlay_modal_container(p))
    .into()
}

fn shortcut_group<'a>(
    p: &'static ThemePalette,
    title: &'static str,
    entries: &[(&'static str, &'static str)],
) -> Element<'a, UiMessage> {
    let mut col = column![Typography::text(title, Typography::MICRO).color(p.accent_primary)]
        .spacing(Spacing::SM);

    for (keys, desc) in entries {
        col = col.push(
            row![
                Typography::text(*desc, Typography::CAPTION).color(p.text_secondary),
                space::horizontal(),
                keycap(p, keys),
            ]
            .spacing(Spacing::SM)
            .align_y(Alignment::Center),
        );
    }

    col.into()
}

// ============================================================================
// 7. Non-Blocking Toast Notification Stack (L5b)
// ============================================================================

fn view_toast_stack<'a>(state: &'a UiState, p: &'static ThemePalette) -> Element<'a, UiMessage> {
    let mut stack_col = column![].spacing(Spacing::SM);
    for toast in &state.toasts {
        let factor = if state.settings.reduced_motion {
            1.0
        } else {
            state.anim.toast_factor(toast.id).clamp(0.0, 1.0)
        };
        let slide_x = (1.0 - factor) * 28.0;
        let toast_el = container(view_toast_item(toast, p)).padding(Padding {
            right: slide_x,
            ..Padding::ZERO
        });
        stack_col = stack_col.push(toast_el);
    }

    container(stack_col)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::End)
        .align_y(Alignment::End)
        .padding(Padding {
            top: Spacing::BASE,
            right: Spacing::BASE,
            bottom: Layout::PLAYER_BAR_HEIGHT + Spacing::BASE,
            left: Spacing::BASE,
        })
        .into()
}

fn view_toast_item<'a>(toast: &'a ToastItem, p: &'static ThemePalette) -> Element<'a, UiMessage> {
    let (icon_id, accent) = match toast.level {
        NotificationLevel::Info => (IconId::Info, p.status_info),
        NotificationLevel::Success => (IconId::CheckCircle, p.status_success),
        NotificationLevel::Warning => (IconId::AlertTriangle, p.status_warning),
        NotificationLevel::Error => (IconId::AlertCircle, p.status_error),
    };

    let mut body_col = column![
        Typography::text(toast.title.as_str(), Typography::BODY_PRIMARY).color(p.text_primary),
        Typography::text(toast.message.as_str(), Typography::CAPTION).color(p.text_secondary),
    ]
    .spacing(Spacing::XXS)
    .width(Length::Fill);

    if let Some(action) = toast.action.as_ref() {
        let mut actions_row = row![].spacing(Spacing::SM).align_y(Alignment::Center);
        let (cta_label, is_connect) = match action {
            ToastAction::OpenDevicePicker => ("Pick Connect Device", true),
            ToastAction::OpenAudioSettings => ("Audio Settings", false),
            ToastAction::OpenLogin => ("Sign In", false),
            ToastAction::OpenOnboarding => ("Open Setup Wizard", false),
            ToastAction::RefreshDevices => ("Refresh Devices", true),
        };

        actions_row = actions_row.push(
            button(
                Typography::text(cta_label, Typography::CAPTION).color(if is_connect {
                    p.connect_blue
                } else {
                    p.text_primary
                }),
            )
            .padding([Spacing::XS, Spacing::SM])
            .style(tokens::secondary_button(p))
            .on_press(UiMessage::TriggerToastAction(action.clone())),
        );

        if matches!(
            action,
            ToastAction::OpenDevicePicker | ToastAction::RefreshDevices
        ) {
            actions_row = actions_row.push(
                button(
                    Typography::text("Audio Settings", Typography::CAPTION).color(p.text_secondary),
                )
                .padding([Spacing::XS, Spacing::SM])
                .style(tokens::ghost_icon_button(p))
                .on_press(UiMessage::TriggerToastAction(
                    ToastAction::OpenAudioSettings,
                )),
            );
        }

        body_col = body_col.push(actions_row);
    }

    let card = container(
        row![
            icons::icon(icon_id, IconSize::MD, accent),
            body_col,
            button(icons::icon(IconId::X, IconSize::XS, p.text_muted))
                .padding(Spacing::XS)
                .style(tokens::ghost_icon_button(p))
                .on_press(UiMessage::DismissToast(toast.id)),
        ]
        .spacing(Spacing::SM)
        .align_y(Alignment::Start),
    )
    .width(Length::Fixed(TOAST_WIDTH))
    .padding(Spacing::MD)
    .style(tokens::toast_container(p, toast.level));

    mouse_area(opaque(card))
        .on_enter(UiMessage::ToastHover(toast.id, true))
        .on_exit(UiMessage::ToastHover(toast.id, false))
        .into()
}

// ============================================================================
// Shared Micro-Helpers & Local Themeable Style Functions
// ============================================================================

fn numbered_step_row<'a>(
    p: &'static ThemePalette,
    step: u8,
    text_str: &'static str,
) -> Element<'a, UiMessage> {
    row![
        container(
            Typography::text(format!("{step}"), Typography::MICRO)
                .color(p.accent_primary)
                .align_x(Alignment::Center),
        )
        .width(Length::Fixed(22.0))
        .height(Length::Fixed(22.0))
        .center_x(Length::Fixed(22.0))
        .center_y(Length::Fixed(22.0))
        .style(tokens::pill_accent_container(p)),
        Typography::text(text_str, Typography::BODY_SECONDARY).color(p.text_primary),
    ]
    .spacing(Spacing::SM)
    .align_y(Alignment::Center)
    .into()
}

fn keycap<'a>(p: &'static ThemePalette, label: &'a str) -> Element<'a, UiMessage> {
    container(Typography::text(label, Typography::MONO_HUD).color(p.text_primary))
        .padding([Spacing::XXS, Spacing::SM])
        .style(tokens::badge_hud_container(p))
        .into()
}

fn subtle_divider<'a>(p: &'static ThemePalette) -> Element<'a, UiMessage> {
    rule::horizontal(1).style(subtle_rule(p)).into()
}

fn mask_client_id(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.len() >= 10 {
        format!("{}••••{}", &trimmed[..4], &trimmed[trimmed.len() - 4..])
    } else if trimmed.is_empty() {
        String::from("Not configured")
    } else {
        String::from("••••")
    }
}

fn animated_scrim_container(
    p: &'static ThemePalette,
    progress: f32,
) -> impl Fn(&Theme) -> container::Style {
    let scrim = Color {
        a: p.scrim_modal.a * progress.clamp(0.0, 1.0),
        ..p.scrim_modal
    };
    move |_theme| container::Style {
        background: Some(Background::Color(scrim)),
        text_color: None,
        border: iced::Border::default(),
        shadow: Elevation::NONE,
        snap: true,
    }
}

fn subtle_rule(p: &'static ThemePalette) -> impl Fn(&Theme) -> rule::Style {
    move |_theme| rule::Style {
        color: p.border_subtle,
        radius: Radius::NONE.into(),
        fill_mode: rule::FillMode::Full,
        snap: true,
    }
}

fn status_callout_container(
    p: &'static ThemePalette,
    accent: Color,
) -> impl Fn(&Theme) -> container::Style {
    let wash = Color { a: 0.14, ..accent };
    move |_theme| container::Style {
        background: Some(Background::Color(wash)),
        text_color: Some(p.text_primary),
        border: Radius::border(accent, 1.0, Radius::LG),
        shadow: Elevation::NONE,
        snap: true,
    }
}

fn status_pill_container(accent: Color) -> impl Fn(&Theme) -> container::Style {
    let wash = Color { a: 0.14, ..accent };
    let ring = Color { a: 0.34, ..accent };
    move |_theme| container::Style {
        background: Some(Background::Color(wash)),
        text_color: Some(accent),
        border: Radius::border(ring, 1.0, Radius::PILL),
        shadow: Elevation::NONE,
        snap: true,
    }
}

fn selectable_card_button(
    p: &'static ThemePalette,
    selected: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (bg, border_color) = if selected {
            (p.accent_soft, p.accent_primary)
        } else {
            match status {
                button::Status::Hovered => (p.bg_hover, p.border_strong),
                button::Status::Pressed => (p.bg_active, p.border_strong),
                button::Status::Active | button::Status::Disabled => {
                    (p.bg_elevated, p.border_subtle)
                }
            }
        };

        button::Style {
            background: Some(Background::Color(bg)),
            text_color: p.text_primary,
            border: Radius::border(border_color, 1.0, Radius::LG),
            shadow: Elevation::NONE,
            snap: true,
        }
    }
}

fn accent_progress_bar(
    p: &'static ThemePalette,
    warning: bool,
) -> impl Fn(&Theme) -> iced::widget::progress_bar::Style {
    let rail = Color {
        a: if p.is_light { 0.16 } else { 0.14 },
        ..p.text_primary
    };
    move |_theme| iced::widget::progress_bar::Style {
        background: Background::Color(rail),
        bar: Background::Color(if warning {
            p.status_warning
        } else {
            p.accent_primary
        }),
        border: Radius::border(Color::TRANSPARENT, 0.0, Radius::PILL),
    }
}

fn accent_toggler(p: &'static ThemePalette) -> impl Fn(&Theme, toggler::Status) -> toggler::Style {
    let rail = Color {
        a: if p.is_light { 0.18 } else { 0.16 },
        ..p.text_primary
    };
    move |_theme, status| {
        let (bg, fg) = match status {
            toggler::Status::Active { is_toggled } | toggler::Status::Hovered { is_toggled } => {
                if is_toggled {
                    (p.accent_primary, p.text_on_accent)
                } else {
                    (rail, p.text_primary)
                }
            }
            toggler::Status::Disabled { .. } => (p.bg_active, p.text_disabled),
        };

        toggler::Style {
            background: Background::Color(bg),
            foreground: Background::Color(fg),
            foreground_border_width: 0.0,
            foreground_border_color: Color::TRANSPARENT,
            background_border_width: 0.0,
            background_border_color: Color::TRANSPARENT,
            text_color: None,
            border_radius: Some(Radius::PILL.into()),
            padding_ratio: 0.14,
        }
    }
}

fn themed_pick_list(
    p: &'static ThemePalette,
) -> impl Fn(&Theme, pick_list::Status) -> pick_list::Style {
    move |_theme, status| {
        let (bg, border_color) = match status {
            pick_list::Status::Active => (p.bg_elevated, p.border_default),
            pick_list::Status::Hovered => (p.bg_hover, p.border_strong),
            pick_list::Status::Opened { .. } => (p.bg_active, p.accent_primary),
        };
        pick_list::Style {
            text_color: p.text_primary,
            placeholder_color: p.text_muted,
            handle_color: p.text_secondary,
            background: Background::Color(bg),
            border: Radius::border(border_color, 1.0, Radius::SM),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{filter_palette_commands, format_asset_size_mb, mask_client_id};
    use crate::state::{PALETTE_COMMANDS, PaletteAction};
    use sourcetify_core::ThemeId;

    #[test]
    fn command_palette_empty_query_returns_all_commands() {
        let results = filter_palette_commands("");
        assert_eq!(results.len(), PALETTE_COMMANDS.len());
        assert!(
            results
                .iter()
                .any(|(_, cmd)| cmd.action == PaletteAction::LoadDemoLibrary)
        );
        assert!(
            results
                .iter()
                .any(|(_, cmd)| cmd.action == PaletteAction::ToggleFpsHud)
        );
        assert!(
            results
                .iter()
                .any(|(_, cmd)| cmd.action == PaletteAction::CheckForUpdates)
        );
        assert!(
            results
                .iter()
                .any(|(_, cmd)| cmd.action == PaletteAction::SetTheme(ThemeId::DaylightCrisp))
        );
    }

    #[test]
    fn command_palette_prefix_gt_filters_commands() {
        let demo = filter_palette_commands(">demo");
        assert_eq!(demo.len(), 1);
        assert_eq!(demo[0].1.action, PaletteAction::LoadDemoLibrary);

        let hud = filter_palette_commands(">fps");
        assert_eq!(hud.len(), 1);
        assert_eq!(hud[0].1.action, PaletteAction::ToggleFpsHud);

        let updates = filter_palette_commands(">update");
        assert!(
            updates
                .iter()
                .any(|(_, cmd)| cmd.action == PaletteAction::CheckForUpdates)
        );
    }

    #[test]
    fn command_palette_case_insensitive_and_trimmed() {
        let wasapi = filter_palette_commands("   WASAPI  ");
        assert_eq!(wasapi.len(), 1);
        assert_eq!(wasapi[0].1.action, PaletteAction::SwitchBackendNative);

        let daylight = filter_palette_commands("  DAYLIGHT ");
        assert_eq!(daylight.len(), 1);
        assert_eq!(
            daylight[0].1.action,
            PaletteAction::SetTheme(ThemeId::DaylightCrisp)
        );
    }

    #[test]
    fn mask_client_id_hides_middle_chars() {
        assert_eq!(
            mask_client_id("1234567890abcdef1234567890abcdef"),
            "1234••••cdef"
        );
        assert_eq!(mask_client_id(""), "Not configured");
    }

    #[test]
    fn format_asset_size_mb_formats_tenths() {
        assert_eq!(format_asset_size_mb(10 * 1024 * 1024), "10.0 MB");
        assert_eq!(format_asset_size_mb(24_742_912), "23.6 MB");
    }
}
