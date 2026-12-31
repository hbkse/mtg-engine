use crate::helpers::*;
use crate::ids::MARROW_GNAWER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Marrow-Gnawer: All Rats have fear.
// {T}, Sacrifice a Rat: Create X 1/1 black Rat creature tokens, where X is the number of Rats you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MARROW_GNAWER, "Marrow-Gnawer", "{3}{B}{B}", &["Rat", "Rogue"], 2, 3)
.legendary()
.with_ability(Ability::grant(ObjectFilter::permanent().subtype("Rat"), Keyword::Fear))
.with_ability(Ability::activated(vec![Cost::Tap, Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Rat").you_control())], vec![], Effect::create_tokens_for(PlayerRef::Controller, token("chk", token_ids::RAT_1_1_BLACK), count(ObjectFilter::permanent().subtype("Rat").you_control()))).with_text("{T}, Sacrifice a Rat: Create X 1/1 black Rat creature tokens, where X is the number of Rats you control."))
}
