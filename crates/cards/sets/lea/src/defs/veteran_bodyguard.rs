use crate::ids::VETERAN_BODYGUARD;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Veteran Bodyguard: As long as this creature is untapped, all damage that would be dealt to you by unblocked creatures is dealt to this creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VETERAN_BODYGUARD,
        "Veteran Bodyguard",
        "{3}{W}{W}",
        &["Human"],
        2,
        5,
    )
    // Rule 614.9.
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().tapped(false),
        },
        StaticAbility::Replace {
            event: ProposedEvent::damage_to_player(
                Who::You,
                Some(ObjectFilter::creature().attacking().unblocked()),
                None,
            ),
            instead: Instead::RedirectTo(ObjectFilter::attached_self()),
        },
    ))
}
