use crate::helpers::*;
use crate::ids::CHARGING_HOOLIGAN;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Charging Hooligan: Whenever this creature attacks, it gets +1/+0 until end of turn for each attacking creature. If a Rat is attacking, this creature gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHARGING_HOOLIGAN,
        "Charging Hooligan",
        "{3}{R}",
        &["Human", "Peasant"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::This,
                    power: count(ObjectFilter::creature().attacking()),
                    toughness: Amount::Fixed(0),
                },
                Effect::when(
                    one_exists(ObjectFilter::creature().subtype("Rat").attacking()),
                    Effect::gain_keyword(Objects::This, Trample),
                ),
            ]),
        )
        .with_text("Whenever this creature attacks, it gets +1/+0 until end of turn for each attacking creature. If a Rat is attacking, this creature gains trample until end of turn."),
    )
}
