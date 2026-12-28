use crate::ids::CUNNING_STRIKE;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cunning Strike: Cunning Strike deals 2 damage to target creature and 2 damage to target player or planeswalker.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CUNNING_STRIKE, "Cunning Strike", "{3}{U}{R}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::player_or_planeswalker().separate_word(),
        ],
        Effect::seq(vec![
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Target(0), Amount::Fixed(2)),
                    (DamageTo::Target(1), Amount::Fixed(2)),
                ],
            ),
            Effect::draw(1),
        ]),
    )
}
