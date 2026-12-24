use crate::ids::AEROMUNCULUS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaCost;

// Aeromunculus: Flying
// {2}{G}{U}: Adapt 1. (If this creature has no +1/+1 counters on it, put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AEROMUNCULUS,
        "Aeromunculus",
        "{1}{G}{U}",
        &["Homunculus", "Mutant"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{2}{G}{U}").unwrap())],
            vec![],
            Effect::adapt(1),
        )
        .with_text("{2}{G}{U}: Adapt 1."),
    )
}
