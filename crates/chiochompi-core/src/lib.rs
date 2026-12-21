//! Pure-Rust catalog, watchlist, and dino prompt logic for the @chiochompi landing page.

pub const CHANNEL_NAME: &str = "Chio Chompi Ch. 【SVP】";
pub const HANDLE: &str = "@chiochompi";
pub const TAGLINE: &str =
    "King-rank boss dinosaur from Stellarverse Productions!! Animator - VTuber - Silly Thing";
pub const CHANNEL_ID: &str = "UCJ4pvspwjnM-hSXqkoIuMGQ";
pub const CHANNEL_URL: &str = "https://youtube.com/@chiochompi";
pub const TWITCH_URL: &str = "https://www.twitch.tv/chiochompi";
pub const TWITTER_URL: &str = "https://twitter.com/ChioChompi";
pub const INSTAGRAM_URL: &str = "https://www.instagram.com/chio_chompi/";

pub const CATEGORIES: &[&str] = &[
    "All",
    "Horror & Thrillers",
    "Zelda & Action",
    "Art & Cozy",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoEntry {
    pub id: u32,
    pub video_id: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    pub published: &'static str,
    pub duration_mins: u32,
    pub summary: &'static str,
}

pub const VIDEOS: &[VideoEntry] = &[
    VideoEntry {
        id: 1,
        video_id: "6XiivLYWBdk",
        title: "CRAZY MAN CHASING ME THROUGH A HOTEL【At Dead of Night】",
        category: "Horror & Thrillers",
        published: "2026-12-18",
        duration_mins: 155,
        summary: "Late-night horror hotel survival in At Dead of Night.",
    },
    VideoEntry {
        id: 2,
        video_id: "NEBgsK8yx_c",
        title: "LET ME OUT【Am I Nima】",
        category: "Horror & Thrillers",
        published: "2026-12-16",
        duration_mins: 120,
        summary: "Creepy psychological thriller playthrough of Am I Nima.",
    },
    VideoEntry {
        id: 3,
        video_id: "_UaD301SW6k",
        title: "I think something is watching us...【Terrible Lizards】",
        category: "Horror & Thrillers",
        published: "2026-12-02",
        duration_mins: 110,
        summary: "Spooky dinosaur horror run in Terrible Lizards.",
    },
    VideoEntry {
        id: 4,
        video_id: "Rn-iJszuiNg",
        title: "Defeating Ganondorf!! (with horses)【Ocarina of Time REMAKE】",
        category: "Zelda & Action",
        published: "2026-12-02",
        duration_mins: 165,
        summary: "5.4k+ view finale defeating Ganondorf in Ocarina of Time REMAKE.",
    },
    VideoEntry {
        id: 5,
        video_id: "easE4jghLG0",
        title: "Challenging The Bosses!!【Ocarina of Time REMAKE】",
        category: "Zelda & Action",
        published: "2026-12-11",
        duration_mins: 140,
        summary: "King-rank boss dinosaur takes on the Ocarina of Time REMAKE bosses.",
    },
    VideoEntry {
        id: 6,
        video_id: "gOokrAH8HXc",
        title: "EVADE THE HELICOPTER!!!【Project Zomboid】",
        category: "Zelda & Action",
        published: "2026-11-22",
        duration_mins: 150,
        summary: "Chaotic survival stream dodging the helicopter event in Project Zomboid.",
    },
    VideoEntry {
        id: 7,
        video_id: "avpXONiCpJ0",
        title: "Don't move. Chio is drawing you.",
        category: "Art & Cozy",
        published: "2026-11-26",
        duration_mins: 125,
        summary: "6.7k+ view live animator drawing session with the pogchomp army.",
    },
    VideoEntry {
        id: 8,
        video_id: "oo3wxVmXHMY",
        title: "Decorating Our Tree!!! 🎄",
        category: "Art & Cozy",
        published: "2026-12-19",
        duration_mins: 105,
        summary: "Cozy holiday tree decorating stream with chat.",
    },
];

pub const PROMPTS: &[&str] = &[
    "Sketch a tiny King-Rank Boss Dino wearing a crown and post with #Dinosartist!",
    "Drop #ChiOnline in chat and survive a horror hotel chase without screaming",
    "Challenge Ganondorf in Ocarina of Time REMAKE with horse power only",
    "Clip the funniest silly-thing moment and tag #BitesizedChio",
    "Share a cozy dino meme in the pogchomp army with #Chiheehee",
    "Evade the Project Zomboid helicopter while organizing your base inventory",
    "Freeze! Chio is drawing you — pick your best pogchomp pose for the canvas",
    "Queue a late-night Stellarverse Productions VOD and hydrate with the army 🦖",
];

/// Filters videos by category ("All" or empty returns all) and case-insensitive substring query.
pub fn filter_videos(category: &str, query: &str) -> Vec<&'static VideoEntry> {
    let q = query.trim().to_ascii_lowercase();
    VIDEOS
        .iter()
        .filter(|v| {
            let cat_ok = category.is_empty()
                || category.eq_ignore_ascii_case("all")
                || v.category.eq_ignore_ascii_case(category);
            if !cat_ok {
                return false;
            }
            if q.is_empty() {
                return true;
            }
            v.title.to_ascii_lowercase().contains(&q)
                || v.category.to_ascii_lowercase().contains(&q)
                || v.summary.to_ascii_lowercase().contains(&q)
        })
        .collect()
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Returns a JSON array of matching videos.
pub fn videos_json(category: &str, query: &str) -> String {
    let rows: Vec<String> = filter_videos(category, query)
        .iter()
        .map(|v| {
            format!(
                "{{\"id\":{},\"video_id\":\"{}\",\"title\":\"{}\",\"category\":\"{}\",\
                 \"published\":\"{}\",\"duration_mins\":{},\"summary\":\"{}\"}}",
                v.id,
                esc(v.video_id),
                esc(v.title),
                esc(v.category),
                esc(v.published),
                v.duration_mins,
                esc(v.summary)
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

/// Deduplicates valid video IDs from a comma-separated string and sums their durations.
pub fn watchlist_summary(ids_csv: &str) -> (usize, u32) {
    let mut seen: Vec<u32> = Vec::new();
    let mut total_mins: u32 = 0;

    for part in ids_csv.split(',') {
        if let Ok(id) = part.trim().parse::<u32>() {
            if !seen.contains(&id) {
                if let Some(video) = VIDEOS.iter().find(|v| v.id == id) {
                    seen.push(id);
                    total_mins += video.duration_mins;
                }
            }
        }
    }
    (seen.len(), total_mins)
}

/// Returns `{"count":N,"total_mins":M}` for the given comma-separated watchlist IDs.
pub fn watchlist_summary_json(ids_csv: &str) -> String {
    let (count, total_mins) = watchlist_summary(ids_csv);
    format!("{{\"count\":{count},\"total_mins\":{total_mins}}}")
}

/// Deterministically selects a boss dino prompt for the given seed.
pub fn dino_prompt(seed: u32) -> &'static str {
    PROMPTS[(seed as usize) % PROMPTS.len()]
}

/// Returns the category filter list as a JSON array.
pub fn categories_json() -> String {
    let rows: Vec<String> = CATEGORIES
        .iter()
        .map(|c| format!("\"{}\"", esc(c)))
        .collect();
    format!("[{}]", rows.join(","))
}

/// Maps viewport width in CSS pixels to a responsive screen tier.
pub fn viewport_tier(width: u32) -> &'static str {
    match width {
        0..=379 => "xs",
        380..=767 => "mobile",
        768..=1023 => "tablet",
        1024..=1599 => "desktop",
        _ => "ultrawide",
    }
}

/// Returns channel and social metadata as JSON.
pub fn channel_meta_json() -> String {
    format!(
        "{{\"name\":\"{}\",\"handle\":\"{}\",\"tagline\":\"{}\",\"channel_id\":\"{}\",\
         \"youtube\":\"{}\",\"twitch\":\"{}\",\"twitter\":\"{}\",\"instagram\":\"{}\"}}",
        esc(CHANNEL_NAME),
        esc(HANDLE),
        esc(TAGLINE),
        esc(CHANNEL_ID),
        esc(CHANNEL_URL),
        esc(TWITCH_URL),
        esc(TWITTER_URL),
        esc(INSTAGRAM_URL)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_videos_returned_for_all_or_empty() {
        assert_eq!(filter_videos("All", "").len(), VIDEOS.len());
        assert_eq!(filter_videos("", "").len(), VIDEOS.len());
    }

    #[test]
    fn category_and_search_filter_case_insensitive() {
        assert_eq!(filter_videos("horror & thrillers", "").len(), 3);
        assert_eq!(filter_videos("ZELDA & ACTION", "").len(), 3);
        assert_eq!(filter_videos("Art & Cozy", "").len(), 2);
        assert_eq!(filter_videos("All", "ganondorf").len(), 1);
        assert_eq!(filter_videos("Art & Cozy", "drawing").len(), 1);
        assert!(filter_videos("Art & Cozy", "hotel").is_empty());
    }

    #[test]
    fn video_ids_are_unique() {
        for v in VIDEOS {
            assert_eq!(VIDEOS.iter().filter(|x| x.id == v.id).count(), 1);
            assert_eq!(
                VIDEOS.iter().filter(|x| x.video_id == v.video_id).count(),
                1
            );
        }
    }

    #[test]
    fn watchlist_deduplicates_and_sums_minutes() {
        assert_eq!(watchlist_summary("1, 4, 1, 999, bad"), (2, 320));
        assert_eq!(watchlist_summary(""), (0, 0));
        assert_eq!(
            watchlist_summary_json("2,8"),
            "{\"count\":2,\"total_mins\":225}"
        );
    }

    #[test]
    fn videos_json_is_valid_shape_and_escaped() {
        let j = videos_json("Art & Cozy", "drawing");
        assert!(j.starts_with('[') && j.ends_with(']'));
        assert!(j.contains("\"video_id\":\"avpXONiCpJ0\""));
        assert_eq!(videos_json("Unknown", ""), "[]");
    }

    #[test]
    fn dino_prompt_wraps_deterministically() {
        assert_eq!(dino_prompt(0), PROMPTS[0]);
        assert_eq!(dino_prompt(PROMPTS.len() as u32), PROMPTS[0]);
        assert_eq!(dino_prompt(3), PROMPTS[3]);
    }

    #[test]
    fn channel_metadata_urls_are_verified() {
        let meta = channel_meta_json();
        assert!(meta.contains("@chiochompi"));
        assert!(meta.contains("UCJ4pvspwjnM-hSXqkoIuMGQ"));
        assert!(CHANNEL_URL.starts_with("https://youtube.com/@chiochompi"));
        assert!(TWITCH_URL.contains("twitch.tv/chiochompi"));
        assert!(TWITTER_URL.contains("twitter.com/ChioChompi"));
    }

    #[test]
    fn categories_and_viewport_tiers_work() {
        let cats = categories_json();
        assert!(cats.starts_with('[') && cats.contains("Horror & Thrillers"));
        assert_eq!(viewport_tier(320), "xs");
        assert_eq!(viewport_tier(390), "mobile");
        assert_eq!(viewport_tier(768), "tablet");
        assert_eq!(viewport_tier(1440), "desktop");
        assert_eq!(viewport_tier(2560), "ultrawide");
    }
}
