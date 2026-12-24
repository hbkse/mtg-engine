use crate::ids::GIANT_CINDERMAW;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Giant Cindermaw: Trample. Players can't gain life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIANT_CINDERMAW,
        "Giant Cindermaw",
        "{2}{R}",
        &["Dinosaur", "Beast"],
        4,
        3,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::Static(StaticAbility::cant_gain_life(Who::Any)))
}
