use crate::helpers::*;
use crate::ids::JOIN_THE_MAESTROS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Join the Maestros: Casualty 2 (As you cast this spell, you may sacrifice a creature with power 2 or greater. When you do, copy this spell.)
// Create a 4/3 black Ogre Warrior creature token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(JOIN_THE_MAESTROS, "Join the Maestros", "{4}{B}")
        .with_ability(Ability::casualty(2))
        .spell(
            vec![],
            Effect::create_tokens(token("snc", token_ids::OGRE_WARRIOR), 1),
        )
}
