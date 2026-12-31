use crate::ids::MASTER_OF_CRUELTIES;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Master of Cruelties: First strike, deathtouch
// This creature can only attack alone.
// Whenever this creature attacks a player and isn't blocked, that player's life total becomes 1. This creature assigns no combat damage this combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASTER_OF_CRUELTIES,
        "Master of Cruelties",
        "{3}{B}{R}",
        &["Demon"],
        1,
        4,
    )
    .with_keywords(&[Keyword::FirstStrike, Keyword::Deathtouch])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksOnlyAlone,
    }))
    .with_ability(
        Ability::triggered(
            // Rules 508.3f / 603.2: attacking a player, not a planeswalker;
            // part of the trigger event, not checked again on resolution.
            Trigger::While {
                trigger: Box::new(Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self())),
                condition: Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::creature().attacking_player(ControllerFilter::Opponent),
                },
            },
            vec![],
            Effect::seq(vec![
                Effect::SetLifeTotal {
                    player: PlayerRef::DefendingPlayer,
                    amount: Amount::Fixed(1),
                },
                Effect::UntilEndOfCombat(Box::new(Effect::restrict(
                    Objects::This,
                    Restriction::AssignsNoCombatDamage,
                ))),
            ]),
        )
        .with_text("Whenever this creature attacks a player and isn't blocked, that player's life total becomes 1. This creature assigns no combat damage this combat."),
    )
}
