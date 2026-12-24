use crate::helpers::*;
use crate::ids::CARNIVOROUS_MOSS_BEAST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Carnivorous Moss-Beast: {5}{G}{G}: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CARNIVOROUS_MOSS_BEAST,
        "Carnivorous Moss-Beast",
        "{4}{G}{G}",
        &["Plant", "Elemental", "Beast"],
        4,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{5}{G}{G}")],
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("{5}{G}{G}: Put a +1/+1 counter on this creature."),
    )
}
