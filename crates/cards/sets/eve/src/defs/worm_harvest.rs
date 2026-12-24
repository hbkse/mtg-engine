use crate::helpers::*;
use crate::ids::WORM_HARVEST;
use crate::token_ids::WORM_1_1_BLACK_GREEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Worm Harvest: Create a 1/1 black and green Worm creature token for each land card in your graveyard.
// Retrace (You may cast this card from your graveyard by discarding a land card in addition to paying its other costs.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WORM_HARVEST, "Worm Harvest", "{2}{B/G}{B/G}{B/G}")
        .with_ability(Ability::retrace())
        .spell(
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("eve", WORM_1_1_BLACK_GREEN),
                count(
                    ObjectFilter::card_in_graveyard()
                        .you_control()
                        .with_type(CardType::Land),
                ),
            ),
        )
}
