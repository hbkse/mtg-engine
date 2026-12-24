use crate::helpers::*;
use crate::ids::UNDERCITY_TROLL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Undercity Troll: Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes renowned.)
// {2}{G}: Regenerate this creature. (The next time this creature would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDERCITY_TROLL,
        "Undercity Troll",
        "{1}{G}",
        &["Troll"],
        2,
        2,
    )
    .with_ability(Ability::renown(1))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{2}{G}: Regenerate this creature."),
    )
}
