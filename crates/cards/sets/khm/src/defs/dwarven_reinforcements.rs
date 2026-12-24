use crate::helpers::*;
use crate::ids::DWARVEN_REINFORCEMENTS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dwarven Reinforcements: Create two 2/1 red Dwarf Berserker creature tokens.
// Foretell {1}{R}
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DWARVEN_REINFORCEMENTS, "Dwarven Reinforcements", "{3}{R}")
        .with_ability(Ability::foretell("{1}{R}"))
        .spell(
            vec![],
            Effect::create_tokens(token("khm", token_ids::DWARF_BERSERKER), 2),
        )
}
