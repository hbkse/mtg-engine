use crate::helpers::*;
use crate::ids::SURTLAND_ELEMENTALIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Surtland Elementalist: As an additional cost to cast this spell, reveal a Giant card from your hand or pay {2}.
// Whenever this creature attacks, you may cast an instant or sorcery spell from your hand without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SURTLAND_ELEMENTALIST,
        "Surtland Elementalist",
        "{5}{U}{U}",
        &["Giant", "Wizard"],
        8,
        8,
    )
    .with_ability(Ability::AdditionalCost(Cost::OneOf(vec![
        Cost::RevealFromHand(ObjectFilter::card_in_hand().subtype("Giant")),
        mana("{2}"),
    ])))
    .with_ability(
        Ability::when_attacks(Effect::may_cast(
            Objects::Matching(
                ObjectFilter::card_in_hand()
                    .you_own()
                    .any_type(&[CardType::Instant, CardType::Sorcery]),
            ),
            true,
        ))
        .with_text("Whenever this creature attacks, you may cast an instant or sorcery spell from your hand without paying its mana cost."),
    )
}
