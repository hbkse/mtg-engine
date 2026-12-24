use crate::helpers::*;
use crate::ids::CRUSH_DISSENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Crush Dissent: Counter target spell unless its controller pays {2}.
// Amass Zombies 2.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRUSH_DISSENT, "Crush Dissent", "{3}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
            Effect::amass_you("Zombie", 2),
        ]),
    )
}
