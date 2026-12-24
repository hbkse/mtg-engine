use crate::helpers::*;
use crate::ids::HARDBRISTLE_BANDIT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Hardbristle Bandit: {T}: Add one mana of any color.
// Whenever you commit a crime, untap this creature. This ability triggers only once each turn. (Targeting opponents, anything they control, and/or cards in their graveyards is a crime.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARDBRISTLE_BANDIT,
        "Hardbristle Bandit",
        "{1}{G}",
        &["Plant", "Rogue"],
        1,
        1,
    )
    .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
    // Rule 700.13.
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::commits_crime(Who::You),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever you commit a crime, untap this creature. This ability triggers only once each turn."),
    )
}
