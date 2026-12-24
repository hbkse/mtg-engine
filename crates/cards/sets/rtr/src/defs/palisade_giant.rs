use crate::ids::PALISADE_GIANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Palisade Giant: All damage that would be dealt to you and other permanents you control is dealt to this creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PALISADE_GIANT,
        "Palisade Giant",
        "{4}{W}{W}",
        &["Giant", "Soldier"],
        2,
        7,
    )
    // Damage to you.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::damage_to_player(Who::You, None, None),
        instead: Instead::RedirectTo(ObjectFilter::attached_self()),
    }))
    // Damage to other permanents you control.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            to: Some(ObjectFilter::permanent().you_control().other()),
            source: ObjectFilter::in_zone(FilterZone::Any),
            opponents_only: false,
            to_player: None,
            combat: None,
        },
        instead: Instead::RedirectTo(ObjectFilter::attached_self()),
    }))
}
