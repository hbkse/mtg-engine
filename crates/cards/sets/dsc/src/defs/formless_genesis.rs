use crate::helpers::*;
use crate::ids::FORMLESS_GENESIS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Formless Genesis: Changeling (This card is every creature type.)
// Create an X/X colorless Shapeshifter creature token with changeling and deathtouch, where X is the number of land cards in your graveyard.
// Retrace (You may cast this card from your graveyard by discarding a land card in addition to paying its other costs.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FORMLESS_GENESIS, "Formless Genesis", "{2}{G}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Shapeshifter"])
        .with_keywords(&[Keyword::Changeling])
        .with_ability(Ability::retrace())
        .spell(
            vec![],
            Effect::sized_tokens(
                token("dsc", token_ids::SHAPESHIFTER_X_X_COLORLESS),
                Amount::Fixed(1),
                count(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Land)
                        .you_own(),
                ),
            ),
        )
}
