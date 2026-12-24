use crate::ids::ABSORBING_MAN_AND_TITANIA;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Absorbing Man and Titania: Double all damage that creature sources you control would deal.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABSORBING_MAN_AND_TITANIA,
        "Absorbing Man and Titania",
        "{3}{R}{G}",
        &["Human", "Villain"],
        4,
        5,
    )
    .legendary()
    // Rule 614.1a: a replacement effect doubling the damage, combat or not,
    // whatever it's dealt to.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            to: None,
            source: ObjectFilter::in_zone(FilterZone::Any)
                .with_type(CardType::Creature)
                .you_control(),
            opponents_only: false,
            to_player: None,
            combat: None,
        },
        instead: Instead::Double,
    }))
}
