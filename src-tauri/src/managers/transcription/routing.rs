//! Language routing: one shortcut, two loaded models. Handy's language
//! detector hears the start of each dictation, and the clip goes to the
//! second model only when the detector is confident it is in that model's
//! language. Everything else goes to the selected model, which can handle
//! both languages, so a wrong guess costs accuracy, never a garbled result.

/// Where one dictation is transcribed.
#[derive(Debug, Clone, PartialEq)]
pub enum Route {
    /// The selected model, in the main language.
    Main,
    /// The second model, in the second language.
    Second,
}

/// The route for detector `candidates` (`(label, p)`, ranked by `p`).
/// `second_label` is the detector's label for the second language.
pub fn choose(candidates: &[(String, f32)], second_label: &str, min_confidence: f32) -> Route {
    match candidates.first() {
        Some((label, p)) if label == second_label && p.is_finite() && *p >= min_confidence => {
            Route::Second
        }
        _ => Route::Main,
    }
}

/// The second model: `configured` when set, else the first of `preference`
/// that `is_downloaded` accepts.
pub fn second_model(
    configured: &str,
    preference: &[&str],
    is_downloaded: impl Fn(&str) -> bool,
) -> Option<String> {
    let configured = configured.trim();
    if !configured.is_empty() {
        return is_downloaded(configured).then(|| configured.to_string());
    }
    preference
        .iter()
        .find(|id| is_downloaded(id))
        .map(|id| id.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ranked(list: &[(&str, f32)]) -> Vec<(String, f32)> {
        list.iter().map(|(l, p)| (l.to_string(), *p)).collect()
    }

    #[test]
    fn confident_second_language_goes_to_second_model() {
        let c = ranked(&[("en", 0.93), ("iw", 0.07)]);
        assert_eq!(choose(&c, "en", 0.75), Route::Second);
    }

    #[test]
    fn unsure_second_language_stays_on_main_model() {
        let c = ranked(&[("en", 0.6), ("iw", 0.4)]);
        assert_eq!(choose(&c, "en", 0.75), Route::Main);
    }

    #[test]
    fn main_language_and_empty_results_stay_on_main_model() {
        assert_eq!(
            choose(&ranked(&[("iw", 0.9), ("en", 0.1)]), "en", 0.75),
            Route::Main
        );
        assert_eq!(choose(&[], "en", 0.75), Route::Main);
        assert_eq!(choose(&ranked(&[("en", f32::NAN)]), "en", 0.0), Route::Main);
    }

    #[test]
    fn second_model_prefers_the_configured_one() {
        let downloaded = |id: &str| id == "parakeet-tdt-0.6b-v3" || id == "moonshine-base";
        let pref = [
            "parakeet-tdt-0.6b-v2",
            "parakeet-tdt-0.6b-v3",
            "moonshine-base",
        ];
        assert_eq!(
            second_model("moonshine-base", &pref, downloaded).as_deref(),
            Some("moonshine-base")
        );
        assert_eq!(
            second_model("", &pref, downloaded).as_deref(),
            Some("parakeet-tdt-0.6b-v3")
        );
        assert_eq!(
            second_model("parakeet-tdt-0.6b-v2", &pref, downloaded),
            None
        );
        assert_eq!(second_model("", &pref, |_| false), None);
    }
}
