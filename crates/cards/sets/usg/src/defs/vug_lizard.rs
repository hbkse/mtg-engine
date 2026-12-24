use crate::ids::VUG_LIZARD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Vug Lizard: Mountainwalk (This creature can't be blocked as long as defending player controls a Mountain.)
// Echo {1}{R}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(VUG_LIZARD, "Vug Lizard", "{1}{R}{R}", &["Lizard"], 3, 4)
        .with_keywords(&[Keyword::Mountainwalk])
        .with_ability(Ability::echo("{1}{R}{R}"))
}
