use crate::helpers::*;
use crate::ids::ELEMENTAL_ERUPTION;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Elemental Eruption: Create a 4/4 red Dragon Elemental creature token with flying and prowess. (Whenever you cast a noncreature spell, it gets +1/+1 until end of turn.)
// Storm (When you cast this spell, copy it for each spell cast before it this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ELEMENTAL_ERUPTION, "Elemental Eruption", "{4}{R}{R}")
        .spell(
            vec![],
            Effect::create_tokens(token("otc", token_ids::DRAGON_ELEMENTAL), 1),
        )
        .with_ability(Ability::storm())
}
