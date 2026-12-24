use crate::helpers::*;
use crate::ids::CURSECATCHER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Cursecatcher: Sacrifice this creature: Counter target instant or sorcery spell unless its controller pays {1}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CURSECATCHER, "Cursecatcher", "{U}", &["Merfolk", "Wizard"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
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
            .with_text("Sacrifice this creature: Counter target instant or sorcery spell unless its controller pays {1}."),
        )
}
