use crate::helpers::*;
use crate::ids::ROYAL_WARDEN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Royal Warden: Phalanx Commander — When this creature enters, create two tapped 2/2 black Necron Warrior artifact creature tokens.
// Unearth {3}{B} ({3}{B}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROYAL_WARDEN, "Royal Warden", "{3}{B}{B}", &["Necron"], 3, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::create_tokens(token("40k", token_ids::NECRON_WARRIOR), 2).tokens_tapped(),
            )
            .with_text("Phalanx Commander — When this creature enters, create two tapped 2/2 black Necron Warrior artifact creature tokens."),
        )
        .with_ability(Ability::unearth("{3}{B}"))
}
