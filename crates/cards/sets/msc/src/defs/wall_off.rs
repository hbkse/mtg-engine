use crate::helpers::*;
use crate::ids::WALL_OFF;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wall Off: This spell costs {1} less to cast for each creature your opponents control.
// Create a 0/4 colorless Wall creature token with defender. You gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WALL_OFF, "Wall Off", "{3}{W}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: Some(opponents_creature()),
            condition: None,
        })
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("msc", token_ids::WALL_0_4_COLORLESS_DEFENDER), 1),
                Effect::gain_life(4),
            ]),
        )
}
