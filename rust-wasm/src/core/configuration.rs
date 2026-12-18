use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const PORTFOLIO_URL: &str = "https://khushgill.vercel.app/";
pub const GITHUB_URL: &str = "https://github.com/khush-debug";
pub const INSTAGRAM_URL: &str = "https://www.instagram.com/kggills";
pub const CONTACT_EMAIL: &str = "kgill3662@gmail.com";
pub const CV_PDF_URL: &str = "/room/Khushman_Singh_Gill_CV.pdf";
pub const TOTAL_SECRETS: usize = 28;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SiteData {
    #[serde(default)]
    pub settings: SiteSettings,
    #[serde(default)]
    pub projects: Vec<Project>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SiteSettings {
    #[serde(rename = "displayName", default = "default_display_name")]
    pub display_name: String,
    #[serde(default = "default_nickname")]
    pub nickname: String,
    #[serde(default = "default_role")]
    pub role: String,
    #[serde(default = "default_location")]
    pub location: String,
    #[serde(default = "default_about")]
    pub about: String,
    #[serde(rename = "contactEmail", default = "default_email")]
    pub contact_email: String,
    #[serde(default)]
    pub linkedin: String,
    #[serde(rename = "resumePdfUrl", default)]
    pub resume_pdf_url: String,
    #[serde(rename = "spotifyPlaylist", default)]
    pub spotify_playlist: String,
    #[serde(default)]
    pub featured: String,
}

fn default_display_name() -> String {
    "Khushman Singh Gill".to_string()
}
fn default_nickname() -> String {
    "Khush".to_string()
}
fn default_role() -> String {
    "Frontend Developer · UI/UX Designer · Brand Strategist · Graphic Designer".to_string()
}
fn default_location() -> String {
    "Punjab, India".to_string()
}
fn default_about() -> String {
    "I'm a designer and frontend developer based in Punjab, India. I build websites, portfolios, and brand identities for creators and small businesses—combining user-centered UI/UX design, modern frontend engineering, graphic design, and brand strategy.".to_string()
}
fn default_email() -> String {
    CONTACT_EMAIL.to_string()
}

impl Default for SiteSettings {
    fn default() -> Self {
        Self {
            display_name: default_display_name(),
            nickname: default_nickname(),
            role: default_role(),
            location: default_location(),
            about: default_about(),
            contact_email: default_email(),
            linkedin: String::new(),
            resume_pdf_url: String::new(),
            spotify_playlist: String::new(),
            featured: "supreme-infosys".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Project {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub year: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub url: String,
    #[serde(rename = "type", default = "default_proj_type")]
    pub kind: String,
    #[serde(default)]
    pub cover: String,
    #[serde(default = "default_true")]
    pub visible: bool,
}

fn default_proj_type() -> String {
    "page".to_string()
}
fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LinkResponse {
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub company: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub open: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlaylistData {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub owner: String,
    #[serde(default)]
    pub cover: String,
    #[serde(default)]
    pub tracks: Vec<Track>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Track {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub artists: String,
    #[serde(default)]
    pub ms: u64,
    #[serde(default)]
    pub uri: String,
    #[serde(default)]
    pub preview: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GuestbookEntry {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CameraMeta {
    pub pos: [f64; 3],
    pub fwd: [f64; 3],
    pub up: [f64; 3],
    pub fov: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScreenMeta {
    pub center: [f64; 3],
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomMeta {
    #[serde(rename = "camA")]
    pub cam_a: CameraMeta,
    #[serde(rename = "camB")]
    pub cam_b: CameraMeta,
    pub screen: ScreenMeta,
    #[serde(default)]
    pub hot: HashMap<String, [[f64; 3]; 2]>,
    #[serde(default)]
    pub notes: Vec<RoomNote>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomNote {
    pub text: String,
    pub corners: [[f64; 3]; 4],
}

#[derive(Debug, Clone)]
pub struct ResumeStat {
    pub value: &'static str,
    pub label: &'static str,
}

#[derive(Debug, Clone)]
pub struct ResumeItem {
    pub title: &'static str,
    pub org: &'static str,
    pub location: &'static str,
    pub dates: &'static str,
    pub bullets: &'static [&'static str],
}

#[derive(Debug, Clone)]
pub struct SkillGroup {
    pub label: &'static str,
    pub items: &'static [&'static str],
}

#[derive(Debug, Clone)]
pub struct HighlightCard {
    pub title: &'static str,
    pub text: &'static str,
}

pub fn default_site_data() -> SiteData {
    SiteData {
        settings: SiteSettings::default(),
        projects: vec![
            Project {
                id: "supreme-infosys".into(),
                title: "Supreme Infosys — Commercial Web Platform".into(),
                category: "Web Development".into(),
                year: "2026".into(),
                description: "Transforming an enterprise hardware catalog into a high-conversion digital storefront built with Next.js, React, and Tailwind CSS.".into(),
                url: "https://lallycomputers.vercel.app/".into(),
                kind: "page".into(),
                cover: String::new(),
                visible: true,
            },
            Project {
                id: "slyphe".into(),
                title: "Slyphe — Brand & Visual Design".into(),
                category: "Brand Identity".into(),
                year: "2026".into(),
                description: "Branding, editorial experience, and luxury storefront visual identity—colors, typography, and digital presence.".into(),
                url: "https://slyphe.vercel.app/".into(),
                kind: "page".into(),
                cover: String::new(),
                visible: true,
            },
            Project {
                id: "khushgill".into(),
                title: "Personal Portfolio — Design & Code".into(),
                category: "Design & Code".into(),
                year: "2026".into(),
                description: "A collection of website, UI/UX, and branding work built with Rust/WebAssembly, Tailwind CSS, and interactive motion.".into(),
                url: PORTFOLIO_URL.into(),
                kind: "page".into(),
                cover: String::new(),
                visible: true,
            },
            Project {
                id: "mikey-ccm".into(),
                title: "Mikey CCM — Creator Portfolio".into(),
                category: "Web Design".into(),
                year: "2026".into(),
                description: "A portfolio for a Roblox creator manager featuring a filterable game roster and direct Discord contact.".into(),
                url: "https://mikeyccm.vercel.app/".into(),
                kind: "page".into(),
                cover: String::new(),
                visible: true,
            },
        ],
    }
}

pub fn resume_stats() -> &'static [ResumeStat] {
    &[
        ResumeStat {
            value: "4+",
            label: "shipped web platforms & brands",
        },
        ResumeStat {
            value: "5",
            label: "core design & dev disciplines",
        },
        ResumeStat {
            value: "UI/UX",
            label: "Figma, design systems & prototyping",
        },
        ResumeStat {
            value: "Code",
            label: "Rust/WASM, Next.js, React & Tailwind",
        },
    ]
}

pub fn resume_experience() -> &'static [ResumeItem] {
    &[ResumeItem {
        title: "Frontend Developer & UI/UX Designer",
        org: "Independent Studio (khushgill.vercel.app)",
        location: "Punjab, India · Global Scope",
        dates: "Present",
        bullets: &[
            "Design clear user journeys, intuitive interfaces, and scalable design systems in Figma.",
            "Build high-performance, responsive websites with Rust/WASM, Next.js, React, Tailwind CSS, and subtle interactive motion.",
            "Create marketing collateral, social media kits, posters, and brand guidelines from concept to launch.",
        ],
    }]
}

pub fn resume_projects() -> &'static [ResumeItem] {
    &[
        ResumeItem {
            title: "Supreme Infosys — Commercial Web Platform",
            org: "lallycomputers.vercel.app",
            location: "E-Commerce · Hardware Retail",
            dates: "2026",
            bullets: &["Transformed an enterprise hardware catalog into a high-conversion digital storefront with organized product categories, clear specs, and responsive multi-device UI."],
        },
        ResumeItem {
            title: "Slyphe — Brand & Visual Design",
            org: "slyphe.vercel.app",
            location: "Brand Identity · Editorial Experience",
            dates: "2026",
            bullets: &["Crafted visual style, brand voice, design tokens (typography & color palette), and online strategy for a luxury storefront."],
        },
        ResumeItem {
            title: "Mikey CCM — Creator Portfolio",
            org: "mikeyccm.vercel.app",
            location: "Web Design · Creator Portfolio",
            dates: "2026",
            bullets: &["Designed and built a portfolio for a Roblox creator manager featuring a filterable game roster and direct contact flow."],
        },
        ResumeItem {
            title: "Personal Portfolio (Khushman Gill)",
            org: "khushgill.vercel.app",
            location: "Design & Code",
            dates: "2026",
            bullets: &["Built an editorial showcase featuring interactive case studies, custom motion, and a Rust/WebAssembly frontend."],
        },
    ]
}

pub fn resume_skills() -> &'static [SkillGroup] {
    &[
        SkillGroup {
            label: "UI/UX & Experience Design",
            items: &[
                "Website Design",
                "UX Strategy",
                "Design Systems",
                "Figma",
                "User Journeys",
            ],
        },
        SkillGroup {
            label: "Frontend Engineering",
            items: &[
                "Rust & WebAssembly",
                "Next.js & React",
                "Responsive UI",
                "Tailwind CSS",
                "Three.js",
                "Interactive Motion",
            ],
        },
        SkillGroup {
            label: "Graphic Design",
            items: &[
                "Digital Art",
                "Marketing Collateral",
                "Posters & Print",
                "Social Media Kits",
                "Visual Hierarchy",
            ],
        },
        SkillGroup {
            label: "Brand Strategy",
            items: &[
                "Visual Identity",
                "Typography",
                "Color Systems",
                "Brand Guidelines",
                "Idea to Launch",
            ],
        },
        SkillGroup {
            label: "Tools & Languages",
            items: &[
                "Figma",
                "Adobe Photoshop",
                "Adobe Illustrator",
                "Vercel",
                "GitHub",
                "English",
                "Punjabi",
                "Hindi",
            ],
        },
    ]
}

pub fn highlight_cards() -> &'static [HighlightCard] {
    &[
        HighlightCard { title: "Supreme Infosys", text: "Enterprise hardware catalog transformed into a responsive digital storefront." },
        HighlightCard { title: "Slyphe Brand Identity", text: "Editorial luxury storefront identity, typography, color tokens, and web strategy." },
        HighlightCard { title: "Mikey CCM", text: "Creator manager portfolio with a filterable game roster and responsive mobile design." },
        HighlightCard { title: "Understand → Deliver", text: "Direct 1-on-1 collaboration from discovery and planning through testing and clean handover." },
    ]
}

pub fn skill_chips() -> &'static [&'static str] {
    &[
        "Rust / WASM",
        "Frontend Development",
        "UI/UX Design",
        "Brand Strategy",
        "Graphic Design",
        "Next.js",
        "React",
        "Tailwind CSS",
        "Three.js",
        "Figma",
        "Photoshop",
        "Illustrator",
        "Design Systems",
    ]
}
