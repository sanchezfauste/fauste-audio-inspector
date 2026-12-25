//! How each state looks: always an icon and words, never colour alone.

use egui::Color32;
use egui_phosphor::fill as icon;
use fi_analysis::Report;
use fi_model::Headline;
use fi_text::Texts;

use super::theme;
use crate::session::TrackState;

pub struct Look {
    pub icon: &'static str,
    pub color: Color32,
    pub words: String,
}

pub fn look(texts: &Texts, state: &TrackState) -> Look {
    let get = |message| texts.get(message, &[]);
    let (icon, color, words) = match state {
        TrackState::Waiting => (icon::HOURGLASS, theme::NEUTRAL_400, get("app-waiting")),
        TrackState::Cancelled => (icon::MINUS_CIRCLE, theme::NEUTRAL_400, get("app-cancelled")),
        TrackState::NotOpened(_) | TrackState::Crashed => {
            (icon::FILE_X, theme::NEUTRAL_400, get("cli-not-analysed"))
        }
        TrackState::Done(report) => return look_of(texts, report),
    };
    Look { icon, color, words }
}

/// How the result of a track looks.
pub fn look_of(texts: &Texts, report: &Report) -> Look {
    let (icon, color) = match report.headline {
        Headline::NoIndications => (icon::CHECK_CIRCLE, theme::GOOD),
        Headline::NotAssessed => (icon::QUESTION, theme::NEUTRAL_400),
        Headline::Suspicious => (icon::WARNING, theme::DOUBT),
        Headline::AlmostCertain => (icon::PROHIBIT, theme::BAD),
        Headline::Damaged => (icon::WARNING_OCTAGON, theme::BAD),
    };
    Look {
        icon,
        color,
        words: texts.headline(report),
    }
}
