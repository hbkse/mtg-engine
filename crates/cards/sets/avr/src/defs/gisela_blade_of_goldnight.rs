use crate::ids::GISELA_BLADE_OF_GOLDNIGHT;
use mtg_engine_core::ability::{
    Ability, Instead, Keyword::*, PreventionAmount, ProposedEvent, StaticAbility, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Gisela, Blade of Goldnight: Flying, first strike
// If a source would deal damage to an opponent or a permanent an opponent controls, that source deals double that damage to that player or permanent instead.
// If a source would deal damage to you or a permanent you control, prevent half that damage, rounded up.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GISELA_BLADE_OF_GOLDNIGHT,
        "Gisela, Blade of Goldnight",
        "{4}{R}{W}{W}",
        &["Angel"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Flying, FirstStrike])
    // Rule 614.1a.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            to: None,
            source: ObjectFilter::in_zone(FilterZone::Any),
            opponents_only: true,
            to_player: None,
            combat: None,
        },
        instead: Instead::Double,
    }))
    // Rules 615.1a / 107.1a; with another player's doubling, the affected
    // player orders the two (616.1).
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::permanent().you_control()),
        to_player: Some(Who::You),
        from: None,
        amount: PreventionAmount::HalfRoundedUp,
        then: None,
    }))
}
