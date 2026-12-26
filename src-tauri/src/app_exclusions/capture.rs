use super::{
    ignores_all_capture, load_rules, rule_with_popup, AppExclusionRule, DbState, Ordering,
    SAFARI_POPUP_OPEN,
};

#[derive(Default)]
pub(crate) struct CaptureRules {
    popup_open: bool,
    previous: Option<AppExclusionRule>,
}

pub(crate) struct CaptureDecision {
    marker: Option<i64>,
    pause: bool,
    pub rule: Option<AppExclusionRule>,
}

impl CaptureDecision {
    pub(crate) fn paused_app<'a>(
        &'a self,
        active_app: Option<&'a String>,
        private_browser: bool,
    ) -> Option<&'a String> {
        active_app
            .or_else(|| self.rule.as_ref().map(|rule| &rule.name))
            .filter(|_| private_browser || self.pause)
    }
}

impl Drop for CaptureRules {
    fn drop(&mut self) {
        SAFARI_POPUP_OPEN.store(false, Ordering::Relaxed);
    }
}

impl CaptureRules {
    pub(crate) fn preserve_if_replaced(&mut self, decision: &CaptureDecision, end: Option<i64>) {
        // The replacement may still be part of the copy that closed the popup.
        if decision.marker != end {
            self.previous.clone_from(&decision.rule);
        }
    }

    pub(crate) fn poll(
        &mut self,
        db: &DbState,
        app: Option<&str>,
        marker: Option<i64>,
    ) -> CaptureDecision {
        #[cfg(target_os = "macos")]
        let observe = crate::paste_target::safari_onepassword_popup_open;
        #[cfg(not(target_os = "macos"))]
        let observe = || Some(false);

        let decision = self.resolve(&load_rules(db), app, marker, observe);
        SAFARI_POPUP_OPEN.store(self.popup_open, Ordering::Relaxed);
        decision
    }

    fn resolve(
        &mut self,
        rules: &[AppExclusionRule],
        app: Option<&str>,
        marker: Option<i64>,
        observe: impl FnOnce() -> Option<bool>,
    ) -> CaptureDecision {
        // Missing focus metadata is not evidence that Safari lost focus.
        let app = app.or_else(|| self.popup_open.then_some("Safari"));
        let mut open = false;
        let mut rule = app.and_then(|name| {
            rule_with_popup(rules, name, || {
                // Failed AX lookups must not turn a known open popup into a close.
                open = observe().unwrap_or(self.popup_open);
                open
            })
        });
        self.popup_open = open;

        // Only the current rule controls the pause indicator. The clipboard
        // may have changed just before focus moved, so apply both rules to
        // this poll's generation, including partial exclusions.
        let pause = rule.as_ref().is_some_and(ignores_all_capture);
        if marker.is_some() {
            let previous = std::mem::replace(&mut self.previous, rule.clone());
            if let Some(previous) = previous {
                if let Some(current) = &mut rule {
                    current.include(&previous);
                } else {
                    rule = Some(previous);
                }
            }
        } else {
            self.previous = None;
        }
        CaptureDecision {
            marker,
            pause,
            rule,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_exclusions::parse_rules;

    #[test]
    fn partial_popup_rule_protects_the_closing_copy_without_pausing_safari() {
        let rules = parse_rules(Some(
            r#"[
            {"name":"Safari","ignoreText":false,"ignoreFiles":false},
            {"name":"1Password","ignoreImages":false,"ignoreFiles":false}
        ]"#,
        ));
        let mut state = CaptureRules::default();
        let safari = Some("Safari");
        state.resolve(&rules, safari, Some(1), || Some(true));
        let closing = state.resolve(&rules, safari, Some(2), || Some(false));
        assert!(!closing.pause);
        let rule = closing.rule.unwrap();
        assert!(rule.ignore_text && rule.ignore_images && !rule.ignore_files);
        let next = state.resolve(&rules, safari, Some(3), || Some(false));
        assert!(!next.rule.unwrap().ignore_text);
    }

    #[test]
    fn a_replacement_during_the_closing_read_inherits_the_partial_rule() {
        let rules = parse_rules(Some(
            r#"[{"name":"1Password","ignoreImages":false,"ignoreFiles":false}]"#,
        ));
        let mut state = CaptureRules::default();
        let safari = Some("Safari");
        state.resolve(&rules, safari, Some(1), || Some(true));
        let closing = state.resolve(&rules, safari, Some(2), || Some(false));
        state.preserve_if_replaced(&closing, Some(3));
        let retry = state.resolve(&rules, safari, Some(3), || Some(false));
        assert!(retry.rule.unwrap().ignore_text);
        assert!(state
            .resolve(&rules, safari, Some(4), || Some(false))
            .rule
            .is_none());
    }

    #[test]
    fn replacement_during_focus_lookup_preserves_even_a_skipped_generation() {
        let mut state = CaptureRules::default();
        let rules = parse_rules(None);
        let safari = Some("Safari");
        state.resolve(&rules, safari, Some(1), || Some(true));
        let closing = state.resolve(&rules, safari, Some(1), || Some(false));
        state.preserve_if_replaced(&closing, Some(2));
        let retry = state.resolve(&rules, safari, Some(2), || Some(false));
        assert!(ignores_all_capture(retry.rule.as_ref().unwrap()));
        state.preserve_if_replaced(&retry, Some(2));
        assert!(state
            .resolve(&rules, safari, Some(3), || Some(false))
            .rule
            .is_none());
    }

    #[test]
    fn inconclusive_observations_preserve_an_open_popup_until_confirmed_closed() {
        let rules = parse_rules(None);
        let mut state = CaptureRules::default();
        let safari = Some("Safari");
        assert!(!state.resolve(&rules, safari, Some(1), || None).pause);
        assert!(state.resolve(&rules, safari, Some(1), || Some(true)).pause);
        assert!(state.resolve(&rules, None, Some(1), || None).pause);
        for marker in 2..5 {
            assert!(state.resolve(&rules, safari, Some(marker), || None).pause);
        }
        let closing = state.resolve(&rules, safari, Some(5), || Some(false));
        assert!(!closing.pause);
        assert!(closing.rule.is_some());
        assert!(state
            .resolve(&rules, safari, Some(6), || None)
            .rule
            .is_none());
    }

    #[test]
    fn leaving_safari_clears_popup_state_and_portable_polls_do_not_overlap() {
        let rules = parse_rules(None);
        let mut state = CaptureRules::default();
        state.resolve(&rules, Some("Safari"), Some(1), || Some(true));
        let exit = state.resolve(&rules, Some("Finder"), Some(2), || panic!());
        assert!(!exit.pause && exit.rule.is_some());
        assert!(!state.popup_open);
        assert!(
            state
                .resolve(&rules, Some("1Password"), None, || panic!())
                .pause
        );
        assert!(state
            .resolve(&rules, Some("Finder"), None, || panic!())
            .rule
            .is_none());
    }
}
