use crate::helpers::*;
use crate::ids::PORTABLE_HOLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Portable Hole: When this artifact enters, exile target nonland permanent an opponent controls with mana value 2 or less until this artifact leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PORTABLE_HOLE, "Portable Hole", "{W}").with_ability(
        // Rule 610.3.
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                nonland_permanent().opponent_controls().max_mana_value(2),
            )],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("When this artifact enters, exile target nonland permanent an opponent controls with mana value 2 or less until this artifact leaves the battlefield."),
    )
}
