use crate::helpers::*;
use crate::ids::WARHOSTS_FRENZY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::state::DelayedAt;

// Warhost's Frenzy: Kicker {B} (You may pay an additional {B} as you cast this spell.)
// Creatures you control get +2/+0 until end of turn. If this spell was kicked, whenever a creature you control dies this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WARHOSTS_FRENZY, "Warhost's Frenzy", "{2}{R}")
        .with_ability(Ability::kicker("{B}"))
        .spell(
            vec![],
            Effect::seq(vec![
                pump_team(2, 0),
                Effect::when(
                    Condition::Kicked,
                    Effect::delayed(
                        DelayedAt::WheneverThisTurn(Box::new(Trigger::dies(
                            creatures_you_control(),
                        ))),
                        Effect::draw(1),
                    ),
                ),
            ]),
        )
}
