use crate::helpers::*;
use crate::ids::WARDEN_OF_THE_INNER_SKY;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Warden of the Inner Sky: As long as this creature has three or more counters on it, it has flying and vigilance.
// Tap three untapped artifacts and/or creatures you control: Put a +1/+1 counter on this creature. Scry 1. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let three_counters = || Condition::AmountAtLeast {
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::TotalCounters,
        },
        n: 3,
    };
    let has = |keyword: Keyword| {
        self_static(
            three_counters(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(keyword)),
            },
        )
    };
    CardDefinition::creature(
        WARDEN_OF_THE_INNER_SKY,
        "Warden of the Inner Sky",
        "{W}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .with_ability(has(Keyword::Flying))
    .with_ability(has(Keyword::Vigilance))
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::tap_matching(artifact_or_creature().you_control().tapped(false), 3)],
            vec![],
            Effect::seq(vec![plus_one_counter(Objects::This), Effect::scry(1)]),
        )
        .with_text("Tap three untapped artifacts and/or creatures you control: Put a +1/+1 counter on this creature. Scry 1. Activate only as a sorcery."),
    )
}
