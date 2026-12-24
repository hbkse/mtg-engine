use crate::helpers::*;
use crate::ids::GRIM_GIGANOTOSAURUS;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Grim Giganotosaurus: {10}{B}{G}: Monstrosity 10. This ability costs {1} less to activate for each creature with power 4 or greater your opponents control. (If this creature isn't monstrous, put ten +1/+1 counters on it and it becomes monstrous.)
// When this creature becomes monstrous, destroy all artifacts and creatures other than this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRIM_GIGANOTOSAURUS,
        "Grim Giganotosaurus",
        "{5}{B}{G}",
        &["Dinosaur"],
        10,
        10,
    )
    .with_ability(Ability::Activated(ActivatedAbility {
        costs_less: Some(count(opponents_creature().min_power(4))),
        text: Some("{10}{B}{G}: Monstrosity 10. This ability costs {1} less to activate for each creature with power 4 or greater your opponents control.".to_string()),
        ..ActivatedAbility::monstrosity(10, "{10}{B}{G}")
    }))
    .with_ability(
        Ability::triggered(
            Trigger::becomes_monstrous(ObjectFilter::attached_self()),
            vec![],
            Effect::Destroy(Objects::Matching(artifact_or_creature().other())),
        )
        .with_text("When this creature becomes monstrous, destroy all artifacts and creatures other than this creature."),
    )
}
