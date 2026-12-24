use crate::helpers::*;
use crate::ids::UNDERHANDED_DESIGNS;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Underhanded Designs: Whenever an artifact you control enters, you may pay {1}. If you do, each opponent loses 1 life and you gain 1 life.
// {1}{B}, Sacrifice this enchantment: Destroy target creature. Activate only if you control two or more artifacts.
pub fn card() -> CardDefinition {
    let artifacts = || ObjectFilter::permanent().with_type(CardType::Artifact);
    CardDefinition::enchantment(UNDERHANDED_DESIGNS, "Underhanded Designs", "{1}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(artifacts().you_control()),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: Some(Box::new(drain(1))),
                    otherwise: None,
                },
            )
            .with_text("Whenever an artifact you control enters, you may pay {1}. If you do, each opponent loses 1 life and you gain 1 life."),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(control_at_least(artifacts(), 2)),
                ..ActivatedAbility::new(
                    vec![mana("{1}{B}"), Cost::SacrificeThis],
                    vec![TargetSpec::creature()],
                    Effect::Destroy(Objects::Target(0)),
                )
            })
            .with_text("{1}{B}, Sacrifice this enchantment: Destroy target creature. Activate only if you control two or more artifacts."),
        )
}
