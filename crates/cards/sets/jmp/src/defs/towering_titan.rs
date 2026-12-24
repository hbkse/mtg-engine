use crate::helpers::*;
use crate::ids::TOWERING_TITAN;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Towering Titan: This creature enters with X +1/+1 counters on it, where X is the total toughness of other creatures you control.
// Sacrifice a creature with defender: All creatures gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOWERING_TITAN,
        "Towering Titan",
        "{4}{G}{G}",
        &["Giant"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Aggregate {
            over: Objects::Matching(creatures_you_control().other()),
            what: Aggregate::TotalToughness,
        },
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::creature().with_keyword(Keyword::Defender),
            )],
            vec![],
            Effect::gain_keyword(
                Objects::Matching(ObjectFilter::creature()),
                Keyword::Trample,
            ),
        )
        .with_text(
            "Sacrifice a creature with defender: All creatures gain trample until end of turn.",
        ),
    )
}
