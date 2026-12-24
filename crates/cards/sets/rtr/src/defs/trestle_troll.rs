use crate::helpers::*;
use crate::ids::TRESTLE_TROLL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Trestle Troll: Defender
// Reach (This creature can block creatures with flying.)
// {1}{B}{G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRESTLE_TROLL,
        "Trestle Troll",
        "{1}{B}{G}",
        &["Troll"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Defender, Keyword::Reach])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}{G}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{1}{B}{G}: Regenerate this creature."),
    )
}
