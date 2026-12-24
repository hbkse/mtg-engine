use crate::ids::EMBERWILDE_AUGUR;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Emberwilde Augur: Sacrifice this creature: It deals 3 damage to target player or planeswalker. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMBERWILDE_AUGUR,
        "Emberwilde Augur",
        "{1}{R}",
        &["Goblin", "Shaman"],
        2,
        1,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::DuringStep(Step::Upkeep),
            ])),
            ..ActivatedAbility::new(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::player_or_planeswalker()],
                Effect::damage(3, 0),
            )
        })
        .with_text("Sacrifice this creature: It deals 3 damage to target player or planeswalker. Activate only during your upkeep."),
    )
}
