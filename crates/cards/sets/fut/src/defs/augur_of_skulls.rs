use crate::helpers::*;
use crate::ids::AUGUR_OF_SKULLS;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Augur of Skulls: {1}{B}: Regenerate this creature.
// Sacrifice this creature: Target player discards two cards. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AUGUR_OF_SKULLS,
        "Augur of Skulls",
        "{1}{B}",
        &["Skeleton", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{1}{B}: Regenerate this creature."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::DuringStep(Step::Upkeep),
            ])),
            ..ActivatedAbility::new(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::player()],
                discard_for(2, PlayerRef::Target(0)),
            )
        })
        .with_text("Sacrifice this creature: Target player discards two cards. Activate only during your upkeep."),
    )
}
