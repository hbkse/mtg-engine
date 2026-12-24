use crate::helpers::*;
use crate::ids::SLIVERSMITH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Sliversmith: {1}, {T}, Discard a card: Create a 1/1 colorless Sliver artifact creature token named Metallic Sliver.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SLIVERSMITH, "Sliversmith", "{2}", &["Spellshaper"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::Tap,
                    Cost::DiscardMatching(ObjectFilter::card_in_hand()),
                ],
                vec![],
                Effect::create_tokens(token("fut", token_ids::METALLIC_SLIVER), 1),
            )
            .with_text("{1}, {T}, Discard a card: Create a 1/1 colorless Sliver artifact creature token named Metallic Sliver."),
        )
}
