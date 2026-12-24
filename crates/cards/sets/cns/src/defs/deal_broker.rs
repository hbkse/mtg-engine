use crate::helpers::*;
use crate::ids::DEAL_BROKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};

// Deal Broker: Draft this card face up.
// Immediately after the draft, you may reveal a card in your card pool. Each other player may offer you one card in their card pool in exchange. You may accept any one offer.
// {T}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    // Our games don't begin with a draft: "Draft this card face up." and "Immediately after the draft,
    // you may reveal a card in your card pool ..." never applied.
    CardDefinition::creature(DEAL_BROKER, "Deal Broker", "{3}", &["Construct"], 2, 3)
        .also_type(CardType::Artifact)
        .with_ability(refers_to_the_draft())
        .with_ability(
            Ability::activated(vec![Cost::Tap], vec![], loot())
                .with_text("{T}: Draw a card, then discard a card."),
        )
}
