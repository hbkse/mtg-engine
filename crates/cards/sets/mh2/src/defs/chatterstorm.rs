use crate::helpers::*;
use crate::ids::CHATTERSTORM;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Chatterstorm: Create a 1/1 green Squirrel creature token.
// Storm (When you cast this spell, copy it for each spell cast before it this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHATTERSTORM, "Chatterstorm", "{1}{G}")
        .spell(
            vec![],
            Effect::create_tokens(token("mh2", token_ids::SQUIRREL), 1),
        )
        .with_ability(Ability::storm())
}
