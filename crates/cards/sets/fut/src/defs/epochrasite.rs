use crate::ids::EPOCHRASITE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Epochrasite: This creature enters with three +1/+1 counters on it if you didn't cast it from your hand.
// When this creature dies, exile it with three time counters on it and it gains suspend. (At the beginning of its owner's upkeep, they remove a time counter. When the last is removed, they may cast this card without paying its mana cost. It has haste.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(EPOCHRASITE, "Epochrasite", "{2}", &["Construct"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(3),
            condition: Some(Condition::Not(Box::new(Condition::CastFromHand))),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::This).named("exiled"),
                    Effect::PutCounters {
                        on: Objects::named("exiled"),
                        counter: CounterKind::time(),
                        count: Amount::Fixed(3),
                    },
                    Effect::gain_suspend(Objects::named("exiled")),
                ]),
            )
            .with_text("When this creature dies, exile it with three time counters on it and it gains suspend."),
        )
}
