use crate::ids::MARTYRS_OF_KORLIS;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Martyrs of Korlis: As long as this creature is untapped, all damage that would be dealt to you by artifacts is dealt to this creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARTYRS_OF_KORLIS,
        "Martyrs of Korlis",
        "{3}{W}{W}",
        &["Human"],
        1,
        6,
    )
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().tapped(false),
        },
        StaticAbility::Replace {
            event: ProposedEvent::damage_to_player(
                Who::You,
                Some(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact)),
                None,
            ),
            instead: Instead::RedirectTo(ObjectFilter::attached_self()),
        },
    ))
}
