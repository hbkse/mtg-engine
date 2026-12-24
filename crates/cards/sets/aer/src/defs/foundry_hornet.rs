use crate::helpers::*;
use crate::ids::FOUNDRY_HORNET;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Foundry Hornet: Flying
// When this creature enters, if you control a creature with a +1/+1 counter on it, creatures your opponents control get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FOUNDRY_HORNET, "Foundry Hornet", "{3}{B}", &["Insect"], 2, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                control_at_least(
                    ObjectFilter::creature().with_counter(CounterKind::PlusOnePlusOne),
                    1,
                ),
                vec![],
                Effect::Pump {
                    what: Objects::Matching(opponents_creatures()),
                    power: Amount::Fixed(-1),
                    toughness: Amount::Fixed(-1),
                },
            )
            .with_text("When this creature enters, if you control a creature with a +1/+1 counter on it, creatures your opponents control get -1/-1 until end of turn."),
        )
}
