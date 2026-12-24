use crate::ids::AUGUR_IL_VEC;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::turn::Step;

// Augur il-Vec: Shadow (This creature can block or be blocked by only creatures with shadow.)
// Sacrifice this creature: You gain 4 life. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AUGUR_IL_VEC,
        "Augur il-Vec",
        "{1}{W}",
        &["Human", "Cleric"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Shadow])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::DuringStep(Step::Upkeep),
            ])),
            ..ActivatedAbility::new(vec![Cost::SacrificeThis], vec![], Effect::gain_life(4))
        })
        .with_text("Sacrifice this creature: You gain 4 life. Activate only during your upkeep."),
    )
}
