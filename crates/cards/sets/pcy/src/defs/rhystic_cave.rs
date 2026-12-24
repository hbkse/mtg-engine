use crate::helpers::*;
use crate::ids::RHYSTIC_CAVE;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Rhystic Cave: {T}: Choose a color. Add one mana of that color unless any player pays {1}. Activate only as an instant.
pub fn card() -> CardDefinition {
    CardDefinition::land(RHYSTIC_CAVE, "Rhystic Cave").with_ability(
        // Rule 605.1a: a mana ability, which asks the players as it resolves.
        mana_ability(
            vec![Cost::Tap],
            unless_any_player_pays(
                cost("{1}"),
                Effect::produce(ManaProduce::Choice {
                    options: all_colors(),
                    count: 1,
                }),
            ),
        )
        .activate_only_as_instant(),
    )
}
