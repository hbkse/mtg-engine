use crate::helpers::*;
use crate::ids::JUNGLE_DELVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Jungle Delver: {3}{G}: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUNGLE_DELVER,
        "Jungle Delver",
        "{G}",
        &["Merfolk", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}")],
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("{3}{G}: Put a +1/+1 counter on this creature."),
    )
}
