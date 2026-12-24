use crate::helpers::*;
use crate::ids::IDOL_OF_FALSE_GODS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Condition, Effect, Objects, Quantity,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Idol of False Gods: {1}{C}, {T}: Create a 0/1 colorless Eldrazi Spawn creature token with "Sacrifice this token: Add {C}."
// Whenever another Eldrazi you control dies, put a +1/+1 counter on this artifact.
// As long as this artifact has eight or more +1/+1 counters on it, it's a 0/0 creature in addition to its other types and it has annihilator 2.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(IDOL_OF_FALSE_GODS, "Idol of False Gods", "{2}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Eldrazi"])
        .with_ability(
            Ability::activated(
                vec![mana("{1}{C}"), Cost::Tap],
                vec![],
                Effect::create_tokens(token("mh3", token_ids::ELDRAZI_SPAWN), 1),
            )
            .with_text("{1}{C}, {T}: Create a 0/1 colorless Eldrazi Spawn creature token with \"Sacrifice this token: Add {C}.\""),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(
                    ObjectFilter::permanent()
                        .subtype("Eldrazi")
                        .you_control()
                        .other(),
                ),
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("Whenever another Eldrazi you control dies, put a +1/+1 counter on this artifact."),
        )
        // Rule 613.6: one effect, applied in layers 4, 6 and 7b.
        .with_ability(Ability::as_long_as(
            Condition::AmountAtLeast {
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
                n: 8,
            },
            StaticAbility::SetCharacteristics {
                filter: ObjectFilter::attached_self(),
                changes: CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_base_pt: Some((0, 0)),
                    add_abilities: vec![Ability::annihilator(2)],
                    ..Default::default()
                },
            },
        ))
}
