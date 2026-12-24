use crate::helpers::*;
use crate::ids::FIRE_NATION_ATTACKS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Fire Nation Attacks: Create two 2/2 red Soldier creature tokens with firebending 1. (Whenever a creature with firebending 1 attacks, add {R}. This mana lasts until end of combat.)
// Flashback {8}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FIRE_NATION_ATTACKS, "Fire Nation Attacks", "{4}{R}")
        .spell(
            vec![],
            Effect::create_tokens(token("tla", token_ids::SOLDIER_2_2_RED_FIREBENDING_1), 2),
        )
        .with_ability(Ability::flashback("{8}{R}"))
}
