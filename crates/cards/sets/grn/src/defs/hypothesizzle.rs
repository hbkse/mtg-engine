use crate::ids::HYPOTHESIZZLE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hypothesizzle: Draw two cards. Then you may discard a nonland card. When you do, Hypothesizzle deals 4 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HYPOTHESIZZLE, "Hypothesizzle", "{3}{U}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(2),
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::DiscardMatching {
                    filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                },
                // Rule 603.12: a reflexive trigger, its target chosen when it
                // triggers.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::creature()],
                    effect: Box::new(Effect::damage(4, 0)),
                })),
                otherwise: None,
            },
        ]),
    )
}
