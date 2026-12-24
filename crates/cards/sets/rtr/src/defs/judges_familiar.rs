use crate::helpers::*;
use crate::ids::JUDGES_FAMILIAR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Judge's Familiar: Flying
// Sacrifice this creature: Counter target instant or sorcery spell unless its controller pays {1}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JUDGES_FAMILIAR, "Judge's Familiar", "{W/U}", &["Bird"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::object(instant_or_sorcery_spell())],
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
            .with_text("Sacrifice this creature: Counter target instant or sorcery spell unless its controller pays {1}."),
        )
}
