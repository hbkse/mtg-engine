use crate::ids::HAMLET_CAPTAIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Hamlet Captain: Whenever this creature attacks or blocks, other Humans you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAMLET_CAPTAIN,
        "Hamlet Captain",
        "{1}{G}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![],
            Effect::Pump {
                what: Objects::Matching(
                    ObjectFilter::permanent()
                        .subtype("Human")
                        .you_control()
                        .other(),
                ),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("Whenever this creature attacks or blocks, other Humans you control get +1/+1 until end of turn."),
    )
}
