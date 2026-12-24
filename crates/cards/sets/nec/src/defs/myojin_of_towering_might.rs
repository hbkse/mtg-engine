use crate::helpers::*;
use crate::ids::MYOJIN_OF_TOWERING_MIGHT;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Myojin of Towering Might: Myojin of Towering Might enters with an indestructible counter on it if you cast it from your hand.
// Remove an indestructible counter from Myojin of Towering Might: Distribute eight +1/+1 counters among any number of target creatures you control. They gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MYOJIN_OF_TOWERING_MIGHT,
        "Myojin of Towering Might",
        "{5}{G}{G}{G}",
        &["Spirit"],
        8,
        8,
    )
    .legendary()
    // Rule 614.1c; an indestructible counter gives the keyword (122.1b).
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: named("indestructible"),
        count: Amount::Fixed(1),
        condition: Some(Condition::CastFromHand),
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: named("indestructible"),
                count: 1,
            }],
            // Rule 601.2d: each target gets at least one counter.
            vec![TargetSpec::creature().you_control().divided(8)],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::EachTarget,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Listings,
                },
                Effect::gain_keyword(Objects::EachTarget, Keyword::Trample),
            ]),
        )
        .with_text("Remove an indestructible counter from Myojin of Towering Might: Distribute eight +1/+1 counters among any number of target creatures you control. They gain trample until end of turn."),
    )
}
