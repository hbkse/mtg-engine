use crate::helpers::*;
use crate::ids::WITCHS_MARK;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Witch's Mark: You may discard a card. If you do, draw two cards.
// Create a Wicked Role token attached to up to one target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WITCHS_MARK, "Witch's Mark", "{1}{R}").spell(
        vec![TargetSpec::object(creatures_you_control()).optional()],
        Effect::seq(vec![
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(2))),
                otherwise: None,
            },
            create_role(token_ids::WICKED, Objects::Target(0)),
        ]),
    )
}
