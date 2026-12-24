use crate::helpers::*;
use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

/// A 1/1 blue Wizard creature token with "{1}, Sacrifice this creature:
/// Counter target noncreature spell unless its controller pays {1}."
pub fn token() -> CardDefinition {
    creature("Wizard", &[Color::Blue], &["Wizard"], 1, 1).with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::SacrificeThis],
            vec![TargetSpec::noncreature_spell()],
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
        .with_text("{1}, Sacrifice this creature: Counter target noncreature spell unless its controller pays {1}."),
    )
}
