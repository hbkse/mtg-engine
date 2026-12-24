use crate::ids::THOR_ASGARDS_AVENGER;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Thor, Asgard's Avenger: Flying
// If another source you control would deal damage to an opponent or a permanent an opponent controls, it deals that much damage plus 1 instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOR_ASGARDS_AVENGER,
        "Thor, Asgard's Avenger",
        "{2}{R}{R}",
        &["God", "Warrior", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Flying])
    // Rule 614.1a: a replacement effect that modifies the damage.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            to: None,
            source: ObjectFilter::in_zone(FilterZone::Any).you_control().other(),
            opponents_only: true,
            to_player: None,
            combat: None,
        },
        instead: Instead::plus(1),
    }))
}
