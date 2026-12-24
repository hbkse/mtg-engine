use crate::ids::PLATED_PEGASUS;
use mtg_engine_core::ability::{Ability, Keyword, PreventionAmount, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Plated Pegasus: Flash (You may cast this spell any time you could cast an instant.)
// Flying
// If a spell would deal damage to a permanent or player, prevent 1 damage that spell would deal to that permanent or player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLATED_PEGASUS,
        "Plated Pegasus",
        "{2}{W}",
        &["Pegasus"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    // Rules 609.7c / 615.10: 1 of each damage event a spell deals.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: None,
        from: Some(ObjectFilter::spell()),
        to_player: None,
        amount: PreventionAmount::N(Amount::Fixed(1)),
        then: None,
    }))
}
