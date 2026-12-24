use crate::helpers::*;
use crate::ids::TROLL_ASCETIC;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Troll Ascetic: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
// {1}{G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TROLL_ASCETIC,
        "Troll Ascetic",
        "{1}{G}{G}",
        &["Troll", "Shaman"],
        3,
        2,
    )
    .with_keywords(&[Hexproof])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{1}{G}: Regenerate this creature."),
    )
}
