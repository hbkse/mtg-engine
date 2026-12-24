use crate::helpers::*;
use crate::ids::SNOWSLOPE_HUNTER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, PlayUntil};

// Snowslope Hunter: Sacrifice another creature or artifact: Exile the top card of your library. You may play it until the end of your next turn. Activate only during your turn and only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SNOWSLOPE_HUNTER,
        "Snowslope Hunter",
        "{2}{R}",
        &["Goblin", "Ranger"],
        2,
        3,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            once_per_turn: true,
            condition: Some(Condition::YourTurn),
            ..ActivatedAbility::new(
                vec![Cost::SacrificeMatching(artifact_or_creature().other())],
                vec![],
                may_play_top(1, None, PlayUntil::EndOfYourNextTurn),
            )
        })
        .with_text("Sacrifice another creature or artifact: Exile the top card of your library. You may play it until the end of your next turn. Activate only during your turn and only once each turn."),
    )
}
