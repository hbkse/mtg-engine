use crate::helpers::*;
use crate::ids::ODRIC_MASTER_TACTICIAN;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Odric, Master Tactician: First strike (This creature deals combat damage before creatures without first strike.)
// Whenever Odric and at least three other creatures attack, you choose which creatures block this combat and how those creatures block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ODRIC_MASTER_TACTICIAN,
        "Odric, Master Tactician",
        "{2}{W}{W}",
        &["Human", "Soldier"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        // Rule 603.2: the other attackers are checked as it attacks.
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::this_attacks()),
                condition: control_at_least(ObjectFilter::creature().attacking().other(), 3),
            },
            vec![],
            // Rule 509.1: you declare the defending player's blockers this
            // combat (none, if you choose; the blocks must be legal).
            Effect::UntilEndOfCombat(Box::new(Effect::this_turn_only(
                StaticAbility::ChoosesOpponentsBlocks,
            ))),
        )
        .with_text("Whenever Odric and at least three other creatures attack, you choose which creatures block this combat and how those creatures block."),
    )
}
