use crate::helpers::*;
use crate::ids::IZZET_CHARM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Izzet Charm: Choose one —
// • Counter target noncreature spell unless its controller pays {2}.
// • Izzet Charm deals 2 damage to target creature.
// • Draw two cards, then discard two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(IZZET_CHARM, "Izzet Charm", "{U}{R}").modal(vec![
        (
            vec![TargetSpec::noncreature_spell()],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        ),
        (vec![TargetSpec::creature()], Effect::damage(2, 0)),
        (vec![], draw_then_discard(2, 2)),
    ])
}
