use crate::helpers::*;
use crate::ids::THAUMATON_TORPEDO;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thaumaton Torpedo: {6}, {T}, Sacrifice this artifact: Destroy target nonland permanent. This ability costs {3} less to activate if you attacked with a Spacecraft this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THAUMATON_TORPEDO, "Thaumaton Torpedo", "{1}").with_ability(
        Ability::Activated(ActivatedAbility {
            costs_less: Some(Amount::IfElse {
                condition: Box::new(Condition::happened_this_turn(
                    EventFilter::attacked(Who::You)
                        .object(ObjectFilter::permanent().subtype("Spacecraft")),
                )),
                then: Box::new(Amount::Fixed(3)),
                otherwise: Box::new(Amount::Fixed(0)),
            }),
            ..ActivatedAbility::new(
                vec![mana("{6}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(nonland_permanent())],
                Effect::Destroy(Objects::Target(0)),
            )
        })
        .with_text("{6}, {T}, Sacrifice this artifact: Destroy target nonland permanent. This ability costs {3} less to activate if you attacked with a Spacecraft this turn."),
    )
}
