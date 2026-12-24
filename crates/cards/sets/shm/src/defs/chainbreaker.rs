use crate::helpers::*;
use crate::ids::CHAINBREAKER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chainbreaker: This creature enters with two -1/-1 counters on it.
// {3}, {T}: Remove a -1/-1 counter from target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHAINBREAKER, "Chainbreaker", "{2}", &["Scarecrow"], 3, 3)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::MinusOneMinusOne,
            count: Amount::Fixed(2),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::RemoveCounters {
                    from: Objects::Target(0),
                    counter: CounterKind::MinusOneMinusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{3}, {T}: Remove a -1/-1 counter from target creature."),
        )
}
