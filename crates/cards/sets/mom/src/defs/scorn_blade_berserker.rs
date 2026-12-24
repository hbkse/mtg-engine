use crate::helpers::*;
use crate::ids::SCORN_BLADE_BERSERKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Scorn-Blade Berserker: Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following ability until end of turn.)
// {1}, Sacrifice this creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCORN_BLADE_BERSERKER,
        "Scorn-Blade Berserker",
        "{B}",
        &["Human", "Berserker"],
        0,
        1,
    )
    .with_backup(
        1,
        vec![
            Ability::activated(
                vec![mana("{1}"), Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{1}, Sacrifice this creature: Draw a card."),
        ],
    )
}
