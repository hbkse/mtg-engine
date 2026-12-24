use crate::helpers::*;
use crate::ids::DISRUPT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Disrupt: Counter target instant or sorcery spell unless its controller pays {1}.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISRUPT, "Disrupt", "{U}").spell(
        vec![TargetSpec::object(instant_or_sorcery_spell())],
        Effect::seq(vec![
            // Rule 118.12: "unless its controller pays".
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
            Effect::draw(1),
        ]),
    )
}
