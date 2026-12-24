use crate::helpers::*;
use crate::ids::HUNTING_PACK;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Hunting Pack: Create a 4/4 green Beast creature token.
// Storm (When you cast this spell, copy it for each spell cast before it this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(HUNTING_PACK, "Hunting Pack", "{5}{G}{G}")
        .spell(
            vec![],
            Effect::create_tokens(token("scg", token_ids::BEAST_4_4_GREEN), 1),
        )
        .with_ability(Ability::storm())
}
