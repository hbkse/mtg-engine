use crate::helpers::*;
use crate::ids::ESCAPE_ARTIST;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Escape Artist: This creature can't be blocked.
// {U}, Discard a card: Return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ESCAPE_ARTIST,
        "Escape Artist",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::DiscardCard],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{U}, Discard a card: Return this creature to its owner's hand."),
    )
}
