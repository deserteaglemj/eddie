use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vote {
    pub case: String,
    pub task: String,
    pub winner: String,
    pub other: String,
    pub margin: String,
    pub scope: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DepEntry {
    pub needs: String,
}

// The first source fits the deliverable when the vote is tied or absent.
// The remaining sources are the alternatives tested for this task.
struct Rule {
    task: &'static str,
    sources: &'static [&'static str],
    matches: Regex,
    exclude: Option<Regex>,
}

fn rule(
    task: &'static str,
    sources: &'static [&'static str],
    include: &str,
    exclude: &str,
) -> Rule {
    let words = |pat: &str| Regex::new(&format!(r"\b(?:{pat})\b")).unwrap();
    Rule {
        task,
        sources,
        matches: words(include),
        exclude: (!exclude.is_empty()).then(|| words(exclude)),
    }
}

static RULES: LazyLock<Vec<Rule>> = LazyLock::new(|| {
    vec![
        rule(
            "",
            &["eddie-rendered-video-qc"],
            r"rendered video qc|video qc|(?:qc|check|inspect|review) (?:(?:my|a|the|this|final) )*(?:render|rendered video|rendered captions|export|audio loudness|caption timing|safe zones|first (?:two|2) seconds)|qc (?:the )?video",
            "",
        ),
        rule(
            "",
            &["eddie-platform-export"],
            r"platform export|(?:export|package) (?:the |this |a )?(?:video |clip |cut )?(?:for|to) (?:tiktok|instagram|reels|youtube|shorts)",
            r"cover|thumbnail",
        ),
        rule(
            "",
            &["hook-mining"],
            r"(?:historical|past|mine|analyze my|best performing) hooks?",
            "",
        ),
        rule(
            "",
            &["comment-responder"],
            r"(?:reply|respond) to (?:a |the |this )?(?:pinned )?comments?",
            "",
        ),
        rule(
            "",
            &["caption-and-hashtags"],
            r"captions? (?:and |with |plus )?(?:hashtags|tags)|(?:hashtags|tags) (?:and |with |plus )?captions?",
            "",
        ),
        rule(
            "",
            &["on-screen-text-writer"],
            r"editorial cues?|on screen text|overlay text|title overlay",
            "",
        ),
        rule(
            "",
            &["creativeclaw-content-calendar"],
            r"(?:publishing|production|posting) (?:content )?calendar",
            "",
        ),
        rule(
            "",
            &["content-calendar"],
            r"(?:editorial|content) calendar",
            "",
        ),
        rule(
            "",
            &["creativeclaw-thumbnail"],
            r"(?:render|generate|export|make|finished|final) (?:a |the |an )?(?:cover|thumbnail)",
            r"cover letter|cover song|cover concept|thumbnail brief|cover brief",
        ),
        rule(
            "",
            &["viral-carousel"],
            r"viral carousel|shareable carousel",
            r"outline",
        ),
        rule(
            "",
            &["carousel-builder"],
            r"carousel.*(?:outline|copy only|structure only|slide text|script only)|outline .*carousel",
            "",
        ),
        rule(
            "hook-set",
            &["creativeclaw-ad-copy", "viral-hook-writer", "virality"],
            r"(?:five|5|set of|batch of|several|multiple|alternative) .{0,55}(?:hooks|opening titles)|(?:hooks|opening titles) (?:set|batch)|(?:sales|selling|conversion|convert|commercial|sales focused|sales driven|paid ad|ad) (?:focused |driven )?(?:hooks?|opening titles?)|(?:hooks?|opening titles?) .*?(?:sales|conversion|convert|sell)",
            "",
        ),
        rule(
            "game",
            &["viral-hook-writer", "creativeclaw-ad-copy"],
            r"(?:single |one )?opening title|(?:game show|game|guessing game|guess the winner|play along|guessing|attention|curiosity|scroll stopping) (?:opening |video )?(?:hooks?|titles?)|(?:hooks?|opening titles?|first two seconds|opener) .*?(?:guess|pick a winner|game|attention|curiosity|stop scrolling)|(?:guess|pick) (?:the |a )?winner",
            "",
        ),
        rule(
            "cover",
            &["cover-thumbnail-brief", "creativeclaw-thumbnail"],
            r"covers?|cover concepts?|thumbnail (?:concept|brief|headline)|cover thumbnail",
            r"render|export|generate|finished|final image|cover letter|cover song|song cover|album cover|music cover",
        ),
        rule(
            "captions",
            &["creativeclaw-captions", "on-screen-text-writer"],
            r"subtitles?|closed captions|speech captions|burn in captions|video captions|on mute|sound off|caption (?:the |this )?(?:video|speech|dialogue)|captions",
            r"(?:tiktok|instagram|social|post|ig|reel) captions?|hashtags",
        ),
        rule(
            "carousel",
            &["creativeclaw-static-ads", "carousel-builder"],
            r"carousels?|swipe posts?|swipe cards?",
            "",
        ),
        rule(
            "story",
            &["story-sequencer", "creativeclaw-plan-video"],
            r"(?:instagram |ig |interactive |tap through )?stories|story sequence|interactive story|instagram story|tap through story",
            r"storyboard|story arc",
        ),
        rule(
            "post",
            &["creativeclaw-post-copy", "caption-and-hashtags"],
            r"(?:tiktok|social|post|instagram|ig|reel) captions?|post copy|caption for (?:a |my |this |the )?(?:tiktok|post|instagram|reel)",
            r"hashtags|subtitles|spoken|burn in|closed captions|video captions",
        ),
        rule(
            "pinned",
            &["cta-writer", "creativeclaw-ad-copy"],
            r"pinned comments?|pin a comment|comment to pin|comment prompt|engagement prompt",
            r"reply to|respond to|mine comments",
        ),
        rule(
            "storyboard",
            &["creativeclaw-plan-video", "reel-scripter"],
            r"storyboards?|story board|12 second cut|shot by shot plan",
            "",
        ),
        rule(
            "script",
            &["creativeclaw-create-ugc-ad", "ugc-creator-brief"],
            r"(?:tiktok shop|creator|ugc|host|taste test|next shoot) (?:video |shoot )?scripts?|script (?:a |the |for |my |next )*(?:creator|ugc|taste test|shoot|tiktok shop)",
            r"brief only|freelancer brief|outreach",
        ),
        rule(
            "experiment",
            &["creativeclaw-creative-test-planner", "analytics-readout"],
            r"(?:next |creative |content |posting |an |a )?experiment|next test|what (?:should|do) (?:i|we) test next|next (?:post |creative )?test|test plan|next a b test",
            r"lab results|historical|past experiments|analyze experiment",
        ),
    ]
});

/// Unscored deliverable aliases.
const ALIASES: &[(&str, &[&str])] = &[
    ("creativeclaw-ad-copy", &["draft an ad", "write an ad"]),
    (
        "viral-hook-writer",
        &["hook", "opening hook", "opening title", "video hook"],
    ),
    ("creativeclaw-build-film", &["into a film"]),
    (
        "creativeclaw-edit-media",
        &[
            "video editing",
            "edit this video",
            "edit my video",
            "edit a video",
            "edit a short",
            "edit the footage",
            "trim footage",
        ],
    ),
    (
        "comment-mining",
        &[
            "mining comments",
            "analyze comments",
            "mine my comments",
            "content ideas from comments",
        ],
    ),
    (
        "analytics-readout",
        &[
            "organic performance analysis",
            "reel performance",
            "retention analysis",
        ],
    ),
    ("creativeclaw-content-review", &["review my draft"]),
    (
        "creativeclaw-meta-ads-analyst",
        &["meta ad results", "analyze meta performance"],
    ),
    ("ugc-creator-brief", &["brief a creator"]),
];

pub fn aliases(source: &str) -> &'static [&'static str] {
    ALIASES
        .iter()
        .find(|(key, _)| *key == source)
        .map_or(&[], |(_, values)| *values)
}

pub fn validate_sources(known: &HashSet<&str>) -> Result<(), String> {
    for source in RULES
        .iter()
        .flat_map(|r| r.sources.iter().copied())
        .chain(ALIASES.iter().map(|(source, _)| *source))
    {
        if !known.contains(source) {
            return Err(format!("unknown policy source: {source}"));
        }
    }
    Ok(())
}

pub fn load_votes(root: &Path) -> Result<Vec<Vote>, String> {
    let text = fs::read_to_string(root.join("preferences.json"))
        .map_err(|e| format!("failed to read preferences.json: {e}"))?;
    let votes: Vec<Vote> = serde_json::from_str(&text)
        .map_err(|e| format!("failed to parse preferences.json: {e}"))?;
    validate_votes(&votes)?;
    Ok(votes)
}

fn validate_votes(votes: &[Vote]) -> Result<(), String> {
    let mut seen = HashSet::new();
    for vote in votes {
        let Some(rule) = RULES
            .iter()
            .find(|r| !r.task.is_empty() && r.task == vote.task)
        else {
            return Err(format!("unknown preference task: {}", vote.task));
        };
        if vote.case.is_empty()
            || !vote
                .case
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
            || !seen.insert(&vote.case)
            || vote.scope.trim().is_empty()
            || !matches!(vote.margin.as_str(), "slightly" | "significantly")
            || !rule.sources.contains(&vote.winner.as_str())
            || vote.winner == vote.other
            || !vote
                .other
                .split(" + ")
                .all(|source| rule.sources.contains(&source))
        {
            return Err(format!("invalid or duplicate preference: {}", vote.case));
        }
    }
    Ok(())
}

pub fn load_deps(root: &Path) -> Result<HashMap<String, DepEntry>, String> {
    let text = fs::read_to_string(root.join("dependencies.json"))
        .map_err(|e| format!("failed to read dependencies.json: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("failed to parse dependencies.json: {e}"))
}

pub struct Decision {
    pub source: &'static str,
    pub reason: String,
    pub cases: Vec<String>,
    pub note: &'static str,
}

pub fn decide(query: &str, votes: &[Vote], allowed: impl Fn(&str) -> bool) -> Option<Decision> {
    let rule = RULES.iter().find(|r| {
        r.matches.is_match(query) && !r.exclude.as_ref().is_some_and(|ex| ex.is_match(query))
    })?;
    let mut counts = HashMap::new();
    let mut cases = Vec::new();
    for vote in votes.iter().filter(|v| v.task == rule.task) {
        *counts.entry(vote.winner.as_str()).or_insert(0usize) += 1;
        cases.push(vote.case.clone());
    }
    let high = counts.values().max().copied().unwrap_or(0);
    let mut leaders = rule
        .sources
        .iter()
        .copied()
        .filter(|&s| counts.get(s) == Some(&high));
    let winner = leaders.next().filter(|_| leaders.next().is_none());
    let selected = winner.unwrap_or(rule.sources[0]);
    if !allowed(selected) {
        // A filtered comparison is only a suggestion. Never transfer its evidence.
        let source = rule.sources.iter().copied().find(|&s| allowed(s))?;
        return Some(Decision {
            source,
            reason: "filtered alternative".into(),
            cases: vec![],
            note: "Requested filters exclude the first choice. Check the deliverable.",
        });
    }
    if winner.is_none() {
        return Some(Decision {
            source: selected,
            reason: "task fit".into(),
            note: if cases.is_empty() {
                ""
            } else {
                "Votes tied. Using deliverable fit."
            },
            cases,
        });
    }
    Some(Decision {
        source: selected,
        reason: format!("preference/{}", rule.task),
        cases,
        note: "Historical creative preference. See the comparison scope in preferences.json. No posted outcome implied.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vote(i: usize, reverse: bool) -> Vote {
        let mut vote = Vote {
            case: format!("sample-{i}"),
            task: "post".into(),
            winner: "creativeclaw-post-copy".into(),
            other: "caption-and-hashtags".into(),
            margin: "slightly".into(),
            scope: "Post copy".into(),
        };
        if reverse {
            std::mem::swap(&mut vote.winner, &mut vote.other);
        }
        vote
    }

    #[test]
    fn more_votes_can_tie_or_reverse_a_preference() {
        let mut votes: Vec<_> = (0..16).map(|i| vote(i, i % 2 == 0)).collect();
        validate_votes(&votes).unwrap();
        let tied = decide("post copy", &votes, |_| true).unwrap();
        assert_eq!(tied.reason, "task fit");
        assert_eq!(tied.source, "creativeclaw-post-copy");
        assert_eq!(tied.cases.len(), 16);

        votes.push(vote(16, true));
        validate_votes(&votes).unwrap();
        let reversed = decide("post copy", &votes, |_| true).unwrap();
        assert_eq!(reversed.source, "caption-and-hashtags");
        assert_eq!(reversed.reason, "preference/post");
        assert_eq!(reversed.cases.len(), 17);
    }

    #[test]
    fn reject_double_counts_and_misplaced_votes() {
        assert!(validate_votes(&[vote(1, false), vote(1, true)]).is_err());
        for invalid in [
            Vote {
                task: "unknown".into(),
                ..vote(1, false)
            },
            Vote {
                winner: "comment-mining".into(),
                ..vote(1, false)
            },
            Vote {
                other: "creativeclaw-post-copy".into(),
                ..vote(1, false)
            },
            Vote {
                scope: String::new(),
                ..vote(1, false)
            },
            Vote {
                margin: "100".into(),
                ..vote(1, false)
            },
        ] {
            assert!(validate_votes(&[invalid]).is_err());
        }
    }
}
