use crate::helpers::*;
use crate::ids::THE_GREAT_HENGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// The Great Henge: This spell costs {X} less to cast, where X is the greatest power among creatures you control.
// {T}: Add {G}{G}. You gain 2 life.
// Whenever a nontoken creature you control enters, put a +1/+1 counter on it and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_GREAT_HENGE, "The Great Henge", "{7}{G}{G}")
        .legendary()
        .with_ability(Ability::CostsLessBy(Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::creature().you_control()),
            what: Aggregate::GreatestPower,
        }))
        .with_ability(tap_mana_ability(Effect::seq(vec![
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green, ManaType::Green])),
            Effect::gain_life(2),
        ])))
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control().token(false)),
                vec![],
                Effect::seq(vec![
                    put_counters(Objects::Triggering, CounterKind::PlusOnePlusOne, 1),
                    Effect::draw(1),
                ]),
            )
            .with_text("Whenever a nontoken creature you control enters, put a +1/+1 counter on it and draw a card."),
        )
}
