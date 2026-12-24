use crate::helpers::*;
use crate::ids::RISE_OF_THE_VARMINTS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Rise of the Varmints: Create X 2/1 green Varmint creature tokens, where X is the number of creature cards in your graveyard.
// Plot {2}{G} (You may pay {2}{G} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RISE_OF_THE_VARMINTS, "Rise of the Varmints", "{3}{G}")
        .spell(
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("otj", token_ids::VARMINT)),
                count: count(creature_card_in_your_graveyard()),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_ability(Ability::plot("{2}{G}"))
}
