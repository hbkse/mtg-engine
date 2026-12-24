use crate::helpers::*;
use crate::ids::BIOMANTIC_MASTERY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Biomantic Mastery: Draw a card for each creature target player controls, then draw a card for each creature another target player controls.
pub fn card() -> CardDefinition {
    let creatures_of =
        |i: usize| count(ObjectFilter::creature().controlled_by(ControllerFilter::TargetPlayer(i)));
    CardDefinition::sorcery(BIOMANTIC_MASTERY, "Biomantic Mastery", "{4}{G/U}{G/U}{G/U}").spell(
        vec![
            TargetSpec::player(),
            TargetSpec::player()
                .different_from_target(0)
                .separate_word(),
        ],
        // Rule 608.2c: in order, each counted as the draw happens.
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: creatures_of(0),
            },
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: creatures_of(1),
            },
        ]),
    )
}
