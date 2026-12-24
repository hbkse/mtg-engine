use crate::ids::GUARDIAN_SERAPH;
use mtg_engine_core::ability::{Ability, Keyword::*, PreventionAmount, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Guardian Seraph: Flying
// If a source an opponent controls would deal damage to you, prevent 1 of that damage.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUARDIAN_SERAPH,
        "Guardian Seraph",
        "{2}{W}{W}",
        &["Angel"],
        3,
        4,
    )
    .with_keywords(&[Flying])
    // Rule 615.10.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: None,
        to_player: Some(Who::You),
        from: Some(ObjectFilter::in_zone(FilterZone::Any).opponent_controls()),
        amount: PreventionAmount::N(Amount::Fixed(1)),
        then: None,
    }))
}
