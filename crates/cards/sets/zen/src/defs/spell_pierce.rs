use crate::helpers::*;
use crate::ids::SPELL_PIERCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Spell Pierce: Counter target noncreature spell unless its controller pays {2}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPELL_PIERCE, "Spell Pierce", "{U}").spell(
        vec![TargetSpec::object(noncreature_spell())],
        // Rule 118.12: "unless its controller pays".
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::Mana {
                mana: cost("{2}"),
                life: 0,
            },
            then: None,
            otherwise: Some(Box::new(Effect::counter(0))),
        },
    )
}
