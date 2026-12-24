use crate::ids::CALAMITY_BEARER;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Calamity Bearer: If a Giant source you control would deal damage to a permanent or player, it deals double that damage to that permanent or player instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CALAMITY_BEARER,
        "Calamity Bearer",
        "{2}{R}{R}",
        &["Giant", "Berserker"],
        3,
        4,
    )
    // Rule 614.1a.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            source: ObjectFilter::in_zone(FilterZone::Any)
                .subtype("Giant")
                .you_control(),
            opponents_only: false,
            to_player: None,
            combat: None,
            to: None,
        },
        instead: Instead::Double,
    }))
}
