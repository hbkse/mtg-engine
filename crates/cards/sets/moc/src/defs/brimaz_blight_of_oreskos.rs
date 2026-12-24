use crate::ids::BRIMAZ_BLIGHT_OF_ORESKOS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Brimaz, Blight of Oreskos: Whenever you cast a Phyrexian creature or artifact creature spell, incubate X, where X is that spell's mana value. (Create an Incubator token with X +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
// At the beginning of each end step, if a Phyrexian died under your control this turn, proliferate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIMAZ_BLIGHT_OF_ORESKOS,
        "Brimaz, Blight of Oreskos",
        "{2}{W}{B}",
        &["Phyrexian", "Cat"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .any_of(vec![
                        ObjectFilter::spell().subtype("Phyrexian"),
                        ObjectFilter::spell().with_type(CardType::Artifact),
                    ]),
            ),
            vec![],
            Effect::incubate(Amount::Quantity {
                of: Objects::Triggering,
                what: Quantity::ManaValue,
            }),
        )
        .with_text("Whenever you cast a Phyrexian creature or artifact creature spell, incubate X, where X is that spell's mana value."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::happened_this_turn(EventFilter::dies(
                ObjectFilter::permanent().subtype("Phyrexian").you_control(),
            )),
            vec![],
            Effect::Proliferate,
        )
        .with_text("At the beginning of each end step, if a Phyrexian died under your control this turn, proliferate."),
    )
}
