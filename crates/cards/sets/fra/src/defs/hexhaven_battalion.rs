use crate::helpers::*;
use crate::ids::HEXHAVEN_BATTALION;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Hexhaven Battalion: Create three 2/2 colorless Wizard Soldier creature tokens named Cadet. Empower Jace 2. (...)
// Basic landcycling {2}
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HEXHAVEN_BATTALION, "Hexhaven Battalion", "{4}{W}{W}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("fra", token_ids::CADET), 3),
                Effect::empower_jace(2),
            ]),
        )
        .with_ability(Ability::typecycling("Basic land", "{2}"))
}
