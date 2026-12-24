use crate::helpers::*;
use crate::ids::FEAR_OF_INFINITY;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fear of Infinity: Flying, lifelink
// This creature can't block.
// Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, you may return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEAR_OF_INFINITY,
        "Fear of Infinity",
        "{1}{U}{B}",
        &["Nightmare"],
        2,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Flying, Lifelink])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        // Rule 113.6k: it works from the graveyard.
        Ability::triggered_from_graveyard(
            eerie(),
            None,
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::This)),
            },
        )
        .with_text("Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, you may return this card from your graveyard to your hand."),
    )
}
