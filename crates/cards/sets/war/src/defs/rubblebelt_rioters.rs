use crate::helpers::*;
use crate::ids::RUBBLEBELT_RIOTERS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};

// Rubblebelt Rioters: Haste
// Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the greatest power among creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUBBLEBELT_RIOTERS,
        "Rubblebelt Rioters",
        "{1}{R}{G}",
        &["Human", "Berserker"],
        0,
        4,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control()),
                    what: Aggregate::GreatestPower,
                },
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the greatest power among creatures you control."),
    )
}
