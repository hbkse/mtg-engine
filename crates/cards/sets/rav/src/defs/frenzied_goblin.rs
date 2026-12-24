use crate::helpers::*;
use crate::ids::FRENZIED_GOBLIN;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Frenzied Goblin: Whenever this creature attacks, you may pay {R}. If you do, target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRENZIED_GOBLIN,
        "Frenzied Goblin",
        "{R}",
        &["Goblin", "Berserker"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature()],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{R}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::restrict(
                    Objects::Target(0),
                    Restriction::CantBlock,
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, you may pay {R}. If you do, target creature can't block this turn."),
    )
}
