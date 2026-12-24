use crate::ids::NAYA_SOULBEAST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Naya Soulbeast: When you cast this spell, each player reveals the top card of their library. This creature enters with X +1/+1 counters on it, where X is the total mana value of all cards revealed this way.
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(NAYA_SOULBEAST, "Naya Soulbeast", "{6}{G}{G}", &["Beast"], 0, 0)
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![],
                Effect::seq(vec![
                    Effect::call(
                        "revealed",
                        Objects::TopOfLibrary {
                            of: PlayerRef::EachPlayer,
                            count: Box::new(Amount::Fixed(1)),
                        },
                    ),
                    Effect::Reveal(Objects::named("revealed")),
                    // Rule 614.1c: the permanent this spell becomes enters
                    // with them; the number is known from now on (the ruling).
                    Effect::EntersWithCounters {
                        what: Objects::Triggering,
                        filter: ObjectFilter::permanent(),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Aggregate {
                            over: Objects::named("revealed"),
                            what: Aggregate::TotalManaValue,
                        },
                    },
                ]),
            )
            .with_text("When you cast this spell, each player reveals the top card of their library. This creature enters with X +1/+1 counters on it, where X is the total mana value of all cards revealed this way."),
        )
        .with_keywords(&[Keyword::Trample])
}
