use crate::helpers::*;
use crate::ids::OMNATH_LOCUS_OF_THE_ROIL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Omnath, Locus of the Roil: When Omnath enters, it deals damage to any target equal to the number of Elementals you control.
// Landfall — Whenever a land you control enters, put a +1/+1 counter on target Elemental you control. If you control eight or more lands, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OMNATH_LOCUS_OF_THE_ROIL,
        "Omnath, Locus of the Roil",
        "{1}{G}{U}{R}",
        &["Elemental"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(ObjectFilter::permanent().subtype("Elemental").you_control()),
            },
        )
        .with_text("When Omnath enters, it deals damage to any target equal to the number of Elementals you control."),
    )
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![TargetSpec::object(ObjectFilter::permanent().subtype("Elemental")).you_control()],
            Effect::seq(vec![
                plus_counter(0),
                Effect::when(
                    control_at_least(ObjectFilter::permanent().with_type(CardType::Land), 8),
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("Landfall — Whenever a land you control enters, put a +1/+1 counter on target Elemental you control. If you control eight or more lands, draw a card."),
    )
}
