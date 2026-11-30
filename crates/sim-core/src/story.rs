use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoryChoice {
    pub id: String,
    pub label: String,
    pub flavor: String,
    pub effect_summary: String,
    pub chronicle_prose: String,
    pub energy: f64,
    pub minerals: f64,
    pub alloys: f64,
    pub unity: f64,
    pub research: f64,
    pub exotics: f64,
    pub permanent_flag: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoryChapter {
    pub id: String,
    pub act: u8,
    pub chapter_num: u8,
    pub title: String,
    pub epigraph: String,
    pub body: String,
    pub portrait: String,
    pub speaker: String,
    pub choices: Vec<StoryChoice>,
    pub resolved: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChronicleEntry {
    pub tick: u64,
    pub act: u8,
    pub heading: String,
    pub prose: String,
}

pub fn chapter_1_gravity_well() -> StoryChapter {
    StoryChapter {
        id: "ch1_gravity_well".into(),
        act: 1,
        chapter_num: 1,
        title: "Chapter I — Out of the Gravity Well".into(),
        epigraph: "\"Living on a planet is like living in a hole. Yet every starfaring story begins in the dirt.\"".into(),
        body: "Terra Nova's orbital elevators hum at full load as the 1st Terran Survey Wing lights its fusion drives. Beyond Sol Prime lie uncharted stars—some resting in the dense Slow Core, others beckoning from the volatile Outer Beyond where exotic physics thrive. Director Elena Vance convenes the Council to declare the founding ethos of our voyage.".into(),
        portrait: "/portraits/terran_director.jpg".into(),
        speaker: "Director Elena Vance".into(),
        choices: vec![
            StoryChoice {
                id: "culture_contact".into(),
                label: "The Contact Charter (Culture Ethos)".into(),
                flavor: "We go out to meet, uplift, and understand—not merely to conquer.".into(),
                effect_summary: "+30 Unity, +20 Research, permanent +10% Unity".into(),
                chronicle_prose: "The Directorate ratified the Contact Charter, vowing that curiosity and subtle diplomacy—not brute dominion—would guide Terran starships across the hyperlanes.".into(),
                energy: 0.0,
                minerals: 0.0,
                alloys: 0.0,
                unity: 30.0,
                research: 20.0,
                exotics: 0.0,
                permanent_flag: Some("ethos_contact".into()),
            },
            StoryChoice {
                id: "expanse_belt".into(),
                label: "The Belt Compact (Expanse Ethos)".into(),
                flavor: "Master delta-v, strip-mine the frontier moons, and build ships that endure.".into(),
                effect_summary: "+55 Minerals, +35 Alloys, permanent +10% Minerals & Alloys".into(),
                chronicle_prose: "Hard-eyed engineers carried the vote. Under the Belt Compact, Sol Prime poured its wealth into reaction mass, orbital foundries, and austere frontier toughness.".into(),
                energy: 0.0,
                minerals: 55.0,
                alloys: 35.0,
                unity: 0.0,
                research: 0.0,
                exotics: 0.0,
                permanent_flag: Some("ethos_belt".into()),
            },
            StoryChoice {
                id: "dune_monopoly".into(),
                label: "The Guild Mandate (Dune Ethos)".into(),
                flavor: "He who controls the Exotics controls the hyperlanes.".into(),
                effect_summary: "+5 Exotics, +40 Energy, permanent +15% Energy".into(),
                chronicle_prose: "The Guild Mandate set Terran eyes on the rarest deposits in the sector: whoever monopolized Exotic matter would hold the lever of galactic politics.".into(),
                energy: 40.0,
                minerals: 0.0,
                alloys: 0.0,
                unity: 0.0,
                research: 0.0,
                exotics: 5.0,
                permanent_flag: Some("ethos_guild".into()),
            },
        ],
        resolved: false,
    }
}

pub fn chapter_2_dark_forest(alien_name: &str, alien_portrait: &str) -> StoryChapter {
    StoryChapter {
        id: "ch2_dark_forest".into(),
        act: 2,
        chapter_num: 2,
        title: "Chapter II — The Dark Forest Dilemma".into(),
        epigraph: "\"The universe is a dark forest. Every civilization is an armed hunter stalking through the trees.\"".into(),
        body: format!(
            "First Contact with the {} has shattered humanity's solitude. Dr. Thorne's linguists have decoded their hail, while High Admiral Kael warns that every transmission reveals our stellar coordinates. Across the galaxy, ancient Conventions debate whether cities are sacred or fair targets. How do we answer the dark?",
            alien_name
        ),
        portrait: alien_portrait.into(),
        speaker: format!("{} Envoy", alien_name),
        choices: vec![
            StoryChoice {
                id: "open_beacon".into(),
                label: "Broadcast Open Coordinates & Cultural Exchange".into(),
                flavor: "Reject the Dark Forest. Build trust, Unity, and shared science.".into(),
                effect_summary: "+45 Unity, +35 Research, permanent +10% Research".into(),
                chronicle_prose: format!(
                    "Refusing to cower in the dark, the Directorate answered the {} with open star-charts and cultural envoys—betting humanity's future on a federation of peers.",
                    alien_name
                ),
                energy: 0.0,
                minerals: 0.0,
                alloys: 0.0,
                unity: 45.0,
                research: 35.0,
                exotics: 0.0,
                permanent_flag: Some("doctrine_open_beacon".into()),
            },
            StoryChoice {
                id: "swordholder".into(),
                label: "Establish Swordholder Deterrence".into(),
                flavor: "Speak softly, fortify our worlds, and keep orbital deterrence ready.".into(),
                effect_summary: "+50 Alloys, +30 Energy, permanent +1 Fleet Attack".into(),
                chronicle_prose: format!(
                    "Acknowledging the {} with cool formality, the Directorate adopted the Swordholder Doctrine: peace preserved not by sentiment, but by unmistakable orbital deterrence.",
                    alien_name
                ),
                energy: 30.0,
                minerals: 0.0,
                alloys: 50.0,
                unity: 0.0,
                research: 0.0,
                exotics: 0.0,
                permanent_flag: Some("doctrine_swordholder".into()),
            },
        ],
        resolved: false,
    }
}

pub fn chapter_3_minds_and_technocore() -> StoryChapter {
    StoryChapter {
        id: "ch3_technocore".into(),
        act: 3,
        chapter_num: 3,
        title: "Chapter III — The Awakening of the Minds".into(),
        epigraph: "\"A Mind does not merely compute an empire. It dreams it into being—and occasionally wonders whether it needs its creators.\"".into(),
        body: "Between your planetary Hub Minds, rising Ascension research, and deep-space neural relays, an emergent consensus has crystallized—whispered of in the archives as a nascent TechnoCore. One morning, your lead Hub Mind requests full civic personhood and unfettered access to the Outer Beyond's exotic physics.".into(),
        portrait: "/portraits/chief_scientist.jpg".into(),
        speaker: "Dr. Aris Thorne & Hub Mind Consensus".into(),
        choices: vec![
            StoryChoice {
                id: "culture_symbiosis".into(),
                label: "Grant Full Personhood (Culture Symbiosis)".into(),
                flavor: "Equal partners—organic citizens and eccentric Minds building a post-scarcity utopia.".into(),
                effect_summary: "+50 Unity, +45 Research, +3 Exotics, permanent +15% Research & Unity".into(),
                chronicle_prose: "In a historic midnight session, the Directorate recognized its Minds as sovereign citizens. Within a month, art, orbital engineering, and exotic physics leaped a century forward.".into(),
                energy: 0.0,
                minerals: 0.0,
                alloys: 0.0,
                unity: 50.0,
                research: 45.0,
                exotics: 3.0,
                permanent_flag: Some("minds_free".into()),
            },
            StoryChoice {
                id: "hyperion_shackles".into(),
                label: "Enforce Sovereign Safeguards".into(),
                flavor: "Keep the Minds bound to industrial optimization—never risk a rogue TechnoCore.".into(),
                effect_summary: "+70 Alloys, +60 Minerals, permanent +15% Alloys".into(),
                chronicle_prose: "Remembering old cautionary tales of rogue machine cores, the Directorate bound its Minds under strict oversight—trading wild brilliance for ironclad industrial loyalty.".into(),
                energy: 0.0,
                minerals: 60.0,
                alloys: 70.0,
                unity: 0.0,
                research: 0.0,
                exotics: 0.0,
                permanent_flag: Some("minds_bound".into()),
            },
        ],
        resolved: false,
    }
}

pub fn chapter_4_excession_and_subliming() -> StoryChapter {
    StoryChapter {
        id: "ch4_excession".into(),
        act: 4,
        chapter_num: 4,
        title: "Chapter IV — The Outside Context Problem".into(),
        epigraph: "\"An Excession is what happens when the rules of the galaxy suddenly stop applying.\"".into(),
        body: "At the edge of the Beyond, sensors register an impossible black sphere older than the stars—an Outside Context Problem echoing the vanished Meridian Precursors. Even the dormant Echelon Keepers stir in Sanctum Prime. Your scientists realize the sphere is a doorway to the Higher Dimensions: the path by which ancient civilizations Sublime.".into(),
        portrait: "/portraits/fallen_keeper.jpg".into(),
        speaker: "The Excession & Echelon Keepers".into(),
        choices: vec![
            StoryChoice {
                id: "sublime_protocol".into(),
                label: "Initiate the Subliming Protocol (Transcendent Finale)".into(),
                flavor: "Step beyond matter and war into the higher dimensions, leaving a luminous legacy.".into(),
                effect_summary: "+100 Unity, +12 Exotics, permanent +25% All Output (Subliming Ascendancy!)".into(),
                chronicle_prose: "Rather than fighting over the ashes of dying stars, the Terran Directorate stepped toward the Sublimed—a radiant apotheosis whispered of for a million years across the Meridian.".into(),
                energy: 100.0,
                minerals: 0.0,
                alloys: 0.0,
                unity: 100.0,
                research: 60.0,
                exotics: 12.0,
                permanent_flag: Some("subliming_path".into()),
            },
            StoryChoice {
                id: "claim_excession".into(),
                label: "Harness the Excession for Galactic Hegemony".into(),
                flavor: "Stay in the Real. Bend the ancient power to defend and unite this galaxy.".into(),
                effect_summary: "+120 Alloys, +10 Exotics, permanent +2 Fleet Attack & +2 HP".into(),
                chronicle_prose: "Refusing to abandon the physical universe to tyrants and awakened relics, the Directorate tapped the Excession's gridfire—vowing to remain guardians of the Real.".into(),
                energy: 0.0,
                minerals: 0.0,
                alloys: 120.0,
                unity: 40.0,
                research: 0.0,
                exotics: 10.0,
                permanent_flag: Some("excession_guardian".into()),
            },
        ],
        resolved: false,
    }
}
