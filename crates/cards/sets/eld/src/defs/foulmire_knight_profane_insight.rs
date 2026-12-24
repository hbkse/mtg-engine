use crate::helpers::*;
use crate::ids::FOULMIRE_KNIGHT_PROFANE_INSIGHT;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Foulmire Knight: Deathtouch
// // Profane Insight: You draw a card and you lose 1 life. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FOULMIRE_KNIGHT_PROFANE_INSIGHT,
        "Foulmire Knight",
        "{B}",
        &["Zombie", "Knight"],
        1,
        1,
    )
    .with_keywords(&[Deathtouch])
    .with_adventure(
        CardDefinition::instant(FOULMIRE_KNIGHT_PROFANE_INSIGHT, "Profane Insight", "{2}{B}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
            ),
    )
}
