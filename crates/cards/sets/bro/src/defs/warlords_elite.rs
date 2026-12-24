use crate::ids::WARLORDS_ELITE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Warlord's Elite: As an additional cost to cast this spell, tap two untapped artifacts, creatures, and/or lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARLORDS_ELITE,
        "Warlord's Elite",
        "{2}{W}",
        &["Human", "Soldier"],
        4,
        4,
    )
    .with_ability(Ability::AdditionalCost(Cost::tap_matching(
        ObjectFilter::permanent()
            .with(Predicate::Type(vec![
                CardType::Artifact,
                CardType::Creature,
                CardType::Land,
            ]))
            .you_control()
            .tapped(false),
        2,
    )))
}
