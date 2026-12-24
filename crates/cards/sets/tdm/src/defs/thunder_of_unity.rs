use crate::helpers::*;
use crate::ids::THUNDER_OF_UNITY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::state::DelayedAt;

// Thunder of Unity: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — You draw two cards and you lose 2 life.
// II, III — Whenever a creature you control enters this turn, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THUNDER_OF_UNITY, "Thunder of Unity", "{R}{W}{B}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::seq(vec![Effect::draw(2), lose(2, PlayerRef::Controller)]),
            )
            .with_text("I — You draw two cards and you lose 2 life."),
        )
        .with_ability(
            Ability::chapter(
                &[2, 3],
                vec![],
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::enters(creatures_you_control()))),
                    drain(1),
                ),
            )
            .with_text("II, III — Whenever a creature you control enters this turn, each opponent loses 1 life and you gain 1 life."),
        )
}
