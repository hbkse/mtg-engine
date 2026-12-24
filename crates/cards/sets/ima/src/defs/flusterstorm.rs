use crate::helpers::*;
use crate::ids::FLUSTERSTORM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Flusterstorm: Counter target instant or sorcery spell unless its controller pays {1}.
// Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLUSTERSTORM, "Flusterstorm", "{U}")
        .spell(
            vec![TargetSpec::object(instant_or_sorcery_spell())],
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
        )
        .with_ability(Ability::storm())
}
