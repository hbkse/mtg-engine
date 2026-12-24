use crate::helpers::*;
use crate::ids::ANCIENT_SILVERBACK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Ancient Silverback: {G}: Regenerate this creature. (The next time this creature would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANCIENT_SILVERBACK,
        "Ancient Silverback",
        "{4}{G}{G}",
        &["Ape"],
        6,
        5,
    )
    .with_ability(
        Ability::activated(vec![mana("{G}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{G}: Regenerate this creature."),
    )
}
