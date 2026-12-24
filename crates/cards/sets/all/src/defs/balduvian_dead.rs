use crate::helpers::*;
use crate::ids::BALDUVIAN_DEAD;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;

// Balduvian Dead: {2}{R}, Exile a creature card from your graveyard: Create a 3/1 black and red Graveborn creature token with haste. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BALDUVIAN_DEAD,"Balduvian Dead","{3}{B}",&["Zombie"],2,3)
.with_ability(
// No Scryfall token set prints this Graveborn.
Ability::activated(vec![mana("{2}{R}"), Cost::exile_cards(creature_card_in_your_graveyard(), 1)], vec![], Effect::seq(vec![Effect::create_tokens(CardDefinition::creature_token("Graveborn", &[Color::Black, Color::Red], &["Graveborn"], 3, 1).with_keywords(&[Keyword::Haste]), 1).named("created"), at_next_end_step(Effect::sacrifice(Objects::named("created")))])).with_text("{2}{R}, Exile a creature card from your graveyard: Create a 3/1 black and red Graveborn creature token with haste. Sacrifice it at the beginning of the next end step."))
}
