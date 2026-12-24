use crate::helpers::*;
use crate::ids::MELOKU_THE_CLOUDED_MIRROR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Meloku the Clouded Mirror: Flying
// {1}, Return a land you control to its owner's hand: Create a 1/1 blue Illusion creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MELOKU_THE_CLOUDED_MIRROR, "Meloku the Clouded Mirror", "{4}{U}", &["Moonfolk", "Wizard"], 2, 4)
.legendary()
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::activated(vec![mana("{1}"), Cost::return_permanent(ObjectFilter::permanent().with_type(CardType::Land).you_control())], vec![], Effect::create_tokens(token("chk", token_ids::ILLUSION_1_1_BLUE_FLYING), 1)).with_text("{1}, Return a land you control to its owner's hand: Create a 1/1 blue Illusion creature token with flying."))
}
