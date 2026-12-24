use crate::helpers::*;
use crate::ids::SHAMBLING_SHELL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Shambling Shell: Sacrifice this creature: Put a +1/+1 counter on target creature.
// Dredge 3 (If you would draw a card, you may mill three cards instead. If you do, return this card from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHAMBLING_SHELL,
        "Shambling Shell",
        "{1}{B}{G}",
        &["Plant", "Zombie"],
        3,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
        )
        .with_text("Sacrifice this creature: Put a +1/+1 counter on target creature."),
    )
    .with_ability(Ability::dredge(3))
}
