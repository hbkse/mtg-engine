use crate::helpers::*;
use crate::ids::FIREFORGERS_PUZZLEKNOT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fireforger's Puzzleknot: When this artifact enters, it deals 1 damage to any target.
// {2}{R}, Sacrifice this artifact: It deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FIREFORGERS_PUZZLEKNOT, "Fireforger's Puzzleknot", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("When this artifact enters, it deals 1 damage to any target."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}{R}"), Cost::SacrificeThis],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("{2}{R}, Sacrifice this artifact: It deals 1 damage to any target."),
        )
}
