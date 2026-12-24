use crate::ids::REM_KAROLUS_STALWART_SLAYER;
use mtg_engine_core::ability::{
    Ability, Instead,
    Keyword::{Flying, Haste},
    ProposedEvent, StaticAbility, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Rem Karolus, Stalwart Slayer: Flying, haste
// If a spell would deal damage to you or another permanent you control, prevent that damage.
// If a spell would deal damage to an opponent or a permanent an opponent controls, it deals that much damage plus 1 instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REM_KAROLUS_STALWART_SLAYER,
        "Rem Karolus, Stalwart Slayer",
        "{1}{R}{W}",
        &["Human", "Knight"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Flying, Haste])
    // Rule 615.1.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::permanent().you_control().other()),
        to_player: Some(Who::You),
        from: Some(ObjectFilter::spell()),
        amount: Default::default(),
        then: None,
    }))
    // Rule 614.1a.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            source: ObjectFilter::spell(),
            opponents_only: true,
            combat: None,
            to: None,
            to_player: None,
        },
        instead: Instead::plus(1),
    }))
}
