use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vote {
    pub case: String,
    pub task: String,
    pub winner: String,
    pub other: String,
    pub margin: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepEntry {
    pub needs: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub related: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plugin_refs: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guides: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workflow: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub if_singing: Option<String>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Curated task boundaries: (task, positive_cues, exclusions).
/// More specific rules have priority.
pub const RULES: &[(&str, &str, &str)] = &[
    (
        "hook-set",
        r"(?:five|5|set of|batch of|several|multiple|alternative) .{0,55}(?:hooks|opening titles)|(?:hooks|opening titles) (?:set|batch)|(?:sales|selling|conversion|convert|commercial|sales focused|sales driven|paid ad|ad) (?:focused |driven )?(?:hooks?|opening titles?)|(?:hooks?|opening titles?) .*?(?:sales|conversion|convert|sell)",
        "",
    ),
    (
        "game",
        r"(?:single |one )?opening title|(?:game show|game|guessing game|guess the winner|play along|guessing|attention|curiosity|scroll stopping) (?:opening |video )?(?:hooks?|titles?)|(?:hooks?|opening titles?|first two seconds|opener) .*?(?:guess|pick a winner|game|attention|curiosity|stop scrolling)|(?:guess|pick) (?:the |a )?winner",
        r"historical|mine hooks|past hooks|editorial cue|on screen text|title overlay",
    ),
    (
        "cover",
        r"covers?|cover concepts?|thumbnail (?:concept|brief|headline)|cover thumbnail",
        r"render|export|generate|finished|final image|make a cover|cover letter|cover song|album cover|music cover",
    ),
    (
        "captions",
        r"subtitles?|closed captions|speech captions|burn in captions|video captions|on mute|sound off|caption (?:the |this )?(?:video|speech|dialogue)|captions",
        r"post caption|tiktok caption|hashtags|instagram caption|caption and tags|social caption",
    ),
    (
        "carousel",
        r"carousels?|swipe posts?|swipe cards?",
        r"outline|copy only|structure only|slide text|script only",
    ),
    (
        "story",
        r"(?:instagram |ig |interactive |tap through )?stories|story sequence|interactive story|instagram story|tap through story",
        r"storyboard|story arc",
    ),
    (
        "post",
        r"(?:tiktok|social|post|instagram|ig|reel) captions?|post copy|caption for (?:a |my |this |the )?(?:tiktok|post|instagram|reel)",
        r"hashtags|subtitles|spoken|burn in",
    ),
    (
        "pinned",
        r"pinned comments?|pin a comment|comment to pin|comment prompt|engagement prompt",
        r"reply to|respond to|mine comments",
    ),
    (
        "storyboard",
        r"storyboards?|story board|12 second cut|shot by shot plan",
        "",
    ),
    (
        "script",
        r"(?:tiktok shop|creator|ugc|host|taste test|next shoot) (?:video |shoot )?scripts?|script (?:a |the |for |my |next )*(?:creator|ugc|taste test|shoot|tiktok shop)",
        r"brief only|freelancer brief|outreach",
    ),
    (
        "experiment",
        r"(?:next |creative |content |posting |an |a )?experiment|what (?:should|do) (?:i|we) test next|next (?:post |creative )?test|test plan|next a b test",
        r"lab results|historical|past experiments|analyze experiment",
    ),
];

/// Unscored deliverable aliases.
pub fn aliases(source: &str) -> &'static [&'static str] {
    match source {
        "creativeclaw-ad-copy" => &["sales hook", "ad hook", "draft an ad", "write an ad"],
        "viral-hook-writer" => &["hook", "opening hook", "opening title", "video hook"],
        "creativeclaw-thumbnail" => &["render a cover", "generate a cover", "finished cover"],
        "creativeclaw-captions" => &["subtitle", "caption video", "caption this video"],
        "creativeclaw-post-copy" => &["tiktok caption", "social caption"],
        "creativeclaw-edit-media" => &[
            "video editing",
            "edit this video",
            "edit my video",
            "edit a video",
            "edit the footage",
            "trim footage",
        ],
        "comment-mining" => &[
            "mining comments",
            "analyze comments",
            "mine my comments",
            "content ideas from comments",
        ],
        "hook-mining" => &[
            "historical hook",
            "historical hook analysis",
            "analyze past hooks",
            "analyze my hooks",
            "best performing hooks",
        ],
        "analytics-readout" => &[
            "organic performance analysis",
            "reel performance",
            "retention analysis",
        ],
        "caption-and-hashtags" => &[
            "tiktok caption and hashtags",
            "post caption and hashtags",
            "post captions and tags",
        ],
        "creativeclaw-create-ugc-ad" => &["creator script", "ugc script"],
        "creativeclaw-creative-test-planner" => &["next experiment"],
        "creativeclaw-static-ads" => &["carousel design"],
        "story-sequencer" => &["instagram stories"],
        "cta-writer" => &["pinned comment"],
        "on-screen-text-writer" => &["overlay text", "editorial cue"],
        "creativeclaw-content-calendar" => &["publishing calendar", "production calendar"],
        "content-calendar" => &["organic content calendar", "editorial calendar"],
        "creativeclaw-content-review" => &["review my draft"],
        "creativeclaw-meta-ads-analyst" => &["meta ad results", "analyze meta performance"],
        "creativeclaw-create-reels" => &["cut long footage into reels"],
        "ugc-creator-brief" => &["brief a creator"],
        _ => &[],
    }
}

pub fn load_votes(root: &Path) -> Result<Vec<Vote>, String> {
    let text = fs::read_to_string(root.join("preferences.json"))
        .map_err(|e| format!("failed to read preferences.json: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("failed to parse preferences.json: {e}"))
}

pub fn load_deps(root: &Path) -> Result<HashMap<String, DepEntry>, String> {
    let text = fs::read_to_string(root.join("dependencies.json"))
        .map_err(|e| format!("failed to read dependencies.json: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("failed to parse dependencies.json: {e}"))
}

pub fn evidence(query: &str, votes: &[Vote]) -> Option<(String, String, Vec<String>)> {
    let hist_re =
        Regex::new(r"\b(?:historical|past|mine|analyze my|best performing) hooks?\b").unwrap();
    if hist_re.is_match(query) {
        return None;
    }
    for (task, pattern, exclude) in RULES {
        let pos = Regex::new(&format!(r"\b(?:{pattern})\b")).unwrap();
        if !pos.is_match(query) {
            continue;
        }
        if !exclude.is_empty() {
            let neg = Regex::new(&format!(r"\b(?:{exclude})\b")).unwrap();
            if neg.is_match(query) {
                continue;
            }
        }
        let matched: Vec<&Vote> = votes.iter().filter(|v| v.task == *task).collect();
        if matched.is_empty() {
            continue;
        }
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for v in &matched {
            *counts.entry(v.winner.as_str()).or_insert(0) += 1;
        }
        let mut ranking: Vec<(&str, usize)> = counts.into_iter().collect();
        ranking.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        if ranking.len() > 1 && ranking[0].1 == ranking[1].1 {
            return None;
        }
        let case_ids = matched.iter().map(|v| v.case.clone()).collect();
        return Some(((*task).to_string(), ranking[0].0.to_string(), case_ids));
    }
    None
}
