use crate::ids::ALI_FROM_CAIRO;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Ali from Cairo: Damage that would reduce your life total to less than 1 reduces it to 1 instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALI_FROM_CAIRO,
        "Ali from Cairo",
        "{2}{R}{R}",
        &["Human"],
        0,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::damage_to_player(Who::You, None, None),
        instead: Instead::ReducesLifeTotalTo(1),
    }))
}
