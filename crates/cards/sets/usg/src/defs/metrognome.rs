use crate::helpers::*;
use crate::ids::METROGNOME;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Metrognome: When a spell or ability an opponent controls causes you to discard this card, create four 1/1 colorless Gnome artifact creature tokens.
// {4}, {T}: Create a 1/1 colorless Gnome artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(METROGNOME, "Metrognome", "{4}")
.with_ability(Ability::triggered(Trigger::DiscardThisCausedBy(Who::Opponent), vec![], Effect::create_tokens(token("lci", token_ids::GNOME), 4)).with_text("When a spell or ability an opponent controls causes you to discard this card, create four 1/1 colorless Gnome artifact creature tokens."))
.with_ability(Ability::activated(vec![mana("{4}"), Cost::Tap], vec![], Effect::create_tokens(token("lci", token_ids::GNOME), 1)).with_text("{4}, {T}: Create a 1/1 colorless Gnome artifact creature token."))
}
