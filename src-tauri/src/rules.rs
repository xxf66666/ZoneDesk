use crate::config::{MatchType, Rule};
use crate::window::WindowInfo;

pub struct RuleMatcher;

impl RuleMatcher {
    pub fn find_match<'a>(rules: &'a [Rule], window: &WindowInfo) -> Option<&'a Rule> {
        rules.iter().find(|rule| Self::matches(rule, window))
    }

    fn matches(rule: &Rule, window: &WindowInfo) -> bool {
        let value = match rule.match_type {
            MatchType::Exe => &window.exe_name,
            MatchType::Title => &window.title,
            MatchType::Class => &window.class_name,
        };
        glob_match::glob_match(&rule.pattern, value)
    }
}
