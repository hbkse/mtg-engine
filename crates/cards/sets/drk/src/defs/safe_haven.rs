use crate::helpers::*;
use crate::ids::SAFE_HAVEN;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Safe Haven: {2}, {T}: Exile target creature you control.
// At the beginning of your upkeep, you may sacrifice this land. If you do, return each card exiled with this land to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::land(SAFE_HAVEN, "Safe Haven")
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::creature().you_control()],
                // Rule 607.2a: linked to the upkeep ability.
                Effect::ExileWithSource(Objects::Target(0)),
            )
            .with_text("{2}, {T}: Exile target creature you control."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::attached_self(),
                    },
                    then: Some(Box::new(Effect::PutOntoBattlefield {
                        what: Objects::ExiledWithThis,
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    })),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of your upkeep, you may sacrifice this land. If you do, return each card exiled with this land to the battlefield under its owner's control."),
        )
}
