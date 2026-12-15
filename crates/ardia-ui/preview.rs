use anyhow::{Context, Result, bail};
use ardia_state::ntp_extras::{NtpExtras, RELEASE_NOTES, TelemetryChoice};
use ardia_state::windows::WindowKind;
use ardia_ui::onboarding::{Step, flow::Source};
use ardia_ui::{MockUiHost, OnboardingRecord, OpenWindowTarget, UiHost};

#[derive(Debug, PartialEq)]
enum Preview {
    Browser,
    HoverCard,
    Components,
    Settings,
    NewTab(NtpCard),
    Onboarding(Option<OnboardingRecord>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum NtpCard {
    Ask,
    CheckIn,
    Postcard,
    Personalize,
}

impl NtpCard {
    fn from_key(key: &str) -> Option<Self> {
        match key {
            "ask" => Some(NtpCard::Ask),
            "check-in" => Some(NtpCard::CheckIn),
            "postcard" => Some(NtpCard::Postcard),
            "personalize" => Some(NtpCard::Personalize),
            _ => None,
        }
    }

    fn extras(self) -> NtpExtras {
        let shown = NtpExtras {
            existing_user: true,
            ..NtpExtras::default()
        };
        match self {
            NtpCard::Ask => NtpExtras {
                telemetry: TelemetryChoice {
                    sharing: false,
                    decided: false,
                    ask_done: false,
                },
                ..shown
            },
            NtpCard::CheckIn => NtpExtras {
                check_in: true,
                ..shown
            },
            NtpCard::Postcard => NtpExtras {
                release_notes: RELEASE_NOTES.first(),
                ..shown
            },
            NtpCard::Personalize => shown,
        }
    }
}

fn preview(args: &[String]) -> Result<Preview> {
    let (step, source) = match args {
        [name] if name == "browser" => return Ok(Preview::Browser),
        [name, card] if name == "browser" && card == "hover-card" => {
            return Ok(Preview::HoverCard);
        }
        [name] if name == "components" => return Ok(Preview::Components),
        [name] if name == "settings" => return Ok(Preview::Settings),
        [name] if name == "ntp" => return Ok(Preview::NewTab(NtpCard::Ask)),
        [name, card] if name == "ntp" => {
            return NtpCard::from_key(card)
                .map(Preview::NewTab)
                .with_context(|| {
                    format!(
                        "unknown New Tab card {card}, expected ask, check-in, postcard or personalize"
                    )
                });
        }
        [] => ("source", None),
        [step] => (step.as_str(), None),
        [step, source] => (step.as_str(), Some(source)),
        _ => bail!(
            "expected browser [hover-card], components, settings, ntp [ask | check-in | postcard | personalize] or an onboarding step and optional source"
        ),
    };
    match Step::from_key(step) {
        Some(Step::Intro) if source.is_none() => return Ok(Preview::Onboarding(None)),
        Some(Step::Intro | Step::Plugins) | None => bail!("unsupported onboarding step {step}"),
        Some(_) => {}
    }
    if let Some(source) = source
        && Source::from_key(source).is_none()
    {
        bail!("unknown browser {source}");
    }
    Ok(Preview::Onboarding(Some(OnboardingRecord {
        step: Some(step.to_owned()),
        source: source.cloned(),
        ..Default::default()
    })))
}

fn open(preview: Preview, cx: &mut gpui::App) -> Result<()> {
    ardia_ui::bind_global_keybindings(cx);
    let host = MockUiHost::fresh();
    #[cfg(target_os = "macos")]
    if preview == Preview::Settings {
        host.enable_preview_popups();
    }
    let url = (preview == Preview::Components)
        .then(|| ardia_ui::InternalPage::Components { section: None }.url());
    let window_id = host
        .open_window(WindowKind::Main, url.as_deref())
        .context("opening the in-memory browser")?;
    if let Preview::NewTab(card) = preview {
        host.stage(|staged| staged.ntp_extras = Some(card.extras()));
        if card == NtpCard::Personalize {
            ardia_ui::ntp::personalize::open_on_launch(cx);
        }
    }
    match preview {
        Preview::HoverCard => {
            ardia_ui::sidebar::hover_card::show_on_launch(cx);
            ardia_ui::open_browser_window(
                host,
                OpenWindowTarget {
                    window_id,
                    ..Default::default()
                },
                cx,
            )
        }
        Preview::Browser | Preview::Components | Preview::NewTab(_) => {
            ardia_ui::open_browser_window(
                host,
                OpenWindowTarget {
                    window_id,
                    ..Default::default()
                },
                cx,
            )
        }
        Preview::Settings => ardia_ui::open_settings_window(host, cx),
        Preview::Onboarding(record) => {
            if let Some(record) = record {
                host.save_onboarding(record);
            }
            ardia_ui::open_onboarding_window(host, cx)
        }
    }?;
    Ok(())
}

fn main() -> Result<()> {
    let preview = preview(&std::env::args().skip(1).collect::<Vec<_>>())?;
    #[cfg(target_os = "macos")]
    ardia_engine::macos::platform::install_background_guard_if_requested()?;
    gpui_platform::application()
        .with_quit_mode(gpui::QuitMode::LastWindowClosed)
        .run(move |cx| {
            if let Err(error) = open(preview, cx) {
                eprintln!("ui-preview: {error:#}");
                std::process::exit(1);
            }
            cx.activate(true);
        });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browser_hover_card_opens_the_browser_with_a_card_shown() {
        assert_eq!(
            preview(&["browser".into(), "hover-card".into()]).unwrap(),
            Preview::HoverCard
        );
        assert!(preview(&["browser".into(), "unknown".into()]).is_err());
    }

    #[test]
    fn components_opens_the_gallery_without_an_onboarding_source() {
        assert_eq!(
            preview(&["components".into()]).unwrap(),
            Preview::Components
        );
        assert!(preview(&["components".into(), "fresh".into()]).is_err());
    }

    #[test]
    fn replay_uses_the_same_onboarding_record_as_the_view() {
        let Preview::Onboarding(Some(record)) =
            preview(&["layout".into(), "fresh".into()]).unwrap()
        else {
            panic!("expected an onboarding record");
        };
        let host = MockUiHost::fresh();
        host.save_onboarding(record);
        let saved = host.onboarding_record().unwrap();
        assert_eq!(saved.step.as_deref(), Some("layout"));
        assert_eq!(saved.source.as_deref(), Some("fresh"));
        assert!(!saved.completed);
    }

    #[test]
    fn each_new_tab_card_preview_shows_that_card() {
        let shown = |args: &[&str]| match preview(
            &args.iter().map(|a| a.to_string()).collect::<Vec<_>>(),
        ) {
            Ok(Preview::NewTab(card)) => card.extras(),
            other => panic!("expected a New Tab preview, got {other:?}"),
        };
        let ask = shown(&["ntp"]);
        assert!(
            ask.telemetry_ask_due(false, false),
            "ntp shows the telemetry ask"
        );
        assert_eq!(shown(&["ntp", "ask"]), ask);
        assert!(shown(&["ntp", "check-in"]).check_in);
        assert!(shown(&["ntp", "postcard"]).release_notes.is_some());
        let personalize = shown(&["ntp", "personalize"]);
        assert!(!personalize.check_in && personalize.release_notes.is_none());
        assert!(preview(&["ntp".into(), "unknown".into()]).is_err());
    }

    #[test]
    fn unknown_inputs_do_not_silently_show_a_different_preview() {
        assert!(preview(&["unknown".into()]).is_err());
        assert!(preview(&["layout".into(), "unknown".into()]).is_err());
        assert!(preview(&["plugins".into()]).is_err());
    }
}
