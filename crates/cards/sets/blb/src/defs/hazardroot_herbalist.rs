use crate::helpers::*;
use crate::ids::HAZARDROOT_HERBALIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hazardroot Herbalist: Whenever you attack, target creature you control gets +1/+0 until end of turn. If that creature is a token, it also gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAZARDROOT_HERBALIST,
        "Hazardroot Herbalist",
        "{2}{G}",
        &["Rabbit", "Druid"],
        1,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Target(0),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature().token(true),
                    },
                    Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
                ),
            ]),
        )
        .with_text("Whenever you attack, target creature you control gets +1/+0 until end of turn. If that creature is a token, it also gains deathtouch until end of turn."),
    )
}
