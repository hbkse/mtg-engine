use crate::helpers::*;
use crate::ids::DRUDGE_SPELL;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Drudge Spell: {B}, Exile two creature cards from your graveyard: Create a 1/1 black Skeleton creature token. It has "{B}: Regenerate this token."
// When this enchantment leaves the battlefield, destroy all Skeleton tokens. They can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DRUDGE_SPELL,"Drudge Spell","{B}{B}")
.with_ability(
// No Scryfall token set prints this Skeleton.
Ability::activated(vec![mana("{B}"), Cost::exile_cards(ObjectFilter::card_in_graveyard().you_own().with_type(CardType::Creature), 2)], vec![], Effect::create_tokens(CardDefinition::creature_token("Skeleton", &[Color::Black], &["Skeleton"], 1, 1).with_ability(Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This)).with_text("{B}: Regenerate this token.")), 1)).with_text("{B}, Exile two creature cards from your graveyard: Create a 1/1 black Skeleton creature token. It has \"{B}: Regenerate this token.\""))
.with_ability(Ability::triggered(Trigger::this_leaves(), vec![], Effect::destroy_no_regeneration(Objects::Matching(ObjectFilter::permanent().subtype("Skeleton").token(true)))).with_text("When this enchantment leaves the battlefield, destroy all Skeleton tokens. They can't be regenerated."))
}
