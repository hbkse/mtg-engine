use crate::helpers::*;
use crate::ids::STALACTITE_STALKER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Stalactite Stalker: Menace
// At the beginning of your end step, if you descended this turn, put a +1/+1 counter on this creature. (You descended if a permanent card was put into your graveyard from anywhere.)
// {2}{B}, Sacrifice this creature: Target creature gets -X/-X until end of turn, where X is this creature's power.
pub fn card() -> CardDefinition {
    // Rule 608.2h: its power as it last existed on the battlefield.
    let minus_power = || {
        Amount::Scaled(
            Box::new(Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            }),
            -1,
        )
    };
    CardDefinition::creature(
        STALACTITE_STALKER,
        "Stalactite Stalker",
        "{B}",
        &["Goblin", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::descended_this_turn(),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("At the beginning of your end step, if you descended this turn, put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}"), Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: minus_power(),
                toughness: minus_power(),
            },
        )
        .with_text("{2}{B}, Sacrifice this creature: Target creature gets -X/-X until end of turn, where X is this creature's power."),
    )
}
