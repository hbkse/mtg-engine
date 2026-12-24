use crate::ids::CHAMPION_LANCER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Champion Lancer: Prevent all damage that would be dealt to this creature by creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAMPION_LANCER,
        "Champion Lancer",
        "{4}{W}{W}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_ability(
        // Rule 615.1a.
        Ability::Static(StaticAbility::Prevent {
            then: None,
            combat: None,
            to: Some(ObjectFilter::attached_self()),
            from: Some(ObjectFilter::creature()),
            to_player: None,
            amount: Default::default(),
        }),
    )
}
