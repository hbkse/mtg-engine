use crate::helpers::*;
use crate::ids::MAGE_HUNTERS_ONSLAUGHT;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, That};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mage Hunters' Onslaught: Destroy target creature or planeswalker.
// Whenever a creature blocks this turn, its controller loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        MAGE_HUNTERS_ONSLAUGHT,
        "Mage Hunters' Onslaught",
        "{2}{B}{B}",
    )
    .spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with_type(CardType::Planeswalker),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::Blocks {
                    what: ObjectFilter::creature(),
                    each_creature: false,
                    blocked: None,
                })),
                lose(1, PlayerRef::ControllerOf(That::Triggering)),
            ),
        ]),
    )
}
