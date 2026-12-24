use crate::helpers::*;
use crate::ids::ROSE_ROOM_TREASURER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, DamageTo, Effect, Objects, PlayerRef, ResolutionCost,
};
use mtg_engine_core::target::TargetSpec;

// Rose Room Treasurer: Alliance — Whenever another creature you control enters, create a Treasure token if this is the first or second time this ability has resolved this turn. Otherwise, you may pay {X}. When you do, this creature deals X damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROSE_ROOM_TREASURER,
        "Rose Room Treasurer",
        "{3}{R}",
        &["Ogre", "Warrior"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![],
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: Amount::ThisAbilityResolutionsThisTurn,
                    n: 3,
                },
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{X}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::any_target()],
                        effect: Box::new(Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Target(0),
                            amount: Amount::X,
                        }),
                    })),
                    otherwise: None,
                },
                Effect::create_tokens(token("ncc", token_ids::TREASURE), 1),
            ),
        )
        .with_text("Alliance — Whenever another creature you control enters, create a Treasure token if this is the first or second time this ability has resolved this turn. Otherwise, you may pay {X}. When you do, this creature deals X damage to any target."),
    )
}
