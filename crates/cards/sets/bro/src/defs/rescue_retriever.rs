use crate::helpers::*;
use crate::ids::RESCUE_RETRIEVER;
use mtg_engine_core::ability::{Ability, Keyword::Flash, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Rescue Retriever: Flash
// When this creature enters, put a +1/+1 counter on each other Soldier you control.
// Prevent all damage that would be dealt to other attacking Soldiers you control.
pub fn card() -> CardDefinition {
    let other_soldiers = || {
        ObjectFilter::permanent()
            .subtype("Soldier")
            .you_control()
            .other()
    };
    CardDefinition::creature(
        RESCUE_RETRIEVER,
        "Rescue Retriever",
        "{3}{W}{W}",
        &["Dog", "Soldier"],
        3,
        3,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::when_enters(plus_one_counter_on(Objects::Matching(other_soldiers()))).with_text(
            "When this creature enters, put a +1/+1 counter on each other Soldier you control.",
        ),
    )
    // Rule 615.1a: a prevention effect for damage to those attackers.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        then: None,
        combat: None,
        to: Some(other_soldiers().attacking()),
        from: None,
        to_player: None,
        amount: Default::default(),
    }))
}
