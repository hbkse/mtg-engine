use crate::ids::BENEVOLENT_UNICORN;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Benevolent Unicorn: If a spell would deal damage to a permanent or player, it deals that much damage minus 1 to that permanent or player instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BENEVOLENT_UNICORN,
        "Benevolent Unicorn",
        "{1}{W}",
        &["Unicorn"],
        1,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::damage_dealt(
            ObjectFilter::spell(),
            Some(ObjectFilter::permanent()),
            Some(Who::Any),
        ),
        instead: Instead::plus(-1),
    }))
}
