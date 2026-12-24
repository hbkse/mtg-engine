use crate::helpers::*;
use crate::ids::KESSIG_WOLFRIDER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kessig Wolfrider: Menace
// {2}{R}, {T}, Exile three cards from your graveyard: Create a 3/2 red Wolf creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KESSIG_WOLFRIDER, "Kessig Wolfrider", "{R}", &["Human", "Knight"], 1, 2)
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::activated(
        vec![mana("{2}{R}"), Cost::Tap, Cost::ExileMatching(ObjectFilter::card_in_graveyard().you_own()), Cost::ExileMatching(ObjectFilter::card_in_graveyard().you_own()), Cost::ExileMatching(ObjectFilter::card_in_graveyard().you_own())],
        vec![],
        Effect::create_tokens(token("vow", token_ids::WOLF_3_2_RED), 1),
    )
    .with_text("{2}{R}, {T}, Exile three cards from your graveyard: Create a 3/2 red Wolf creature token."))
}
