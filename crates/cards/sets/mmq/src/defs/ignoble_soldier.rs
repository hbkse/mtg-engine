use crate::ids::IGNOBLE_SOLDIER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ignoble Soldier: Whenever this creature becomes blocked, prevent all combat damage that would be dealt by it this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IGNOBLE_SOLDIER, "Ignoble Soldier", "{2}{W}", &["Human", "Soldier"], 3, 1)
        .with_ability(
            Ability::triggered(
                // Rule 509.3d: once, however many creatures block it.
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    by: None,
                },
                vec![],
                DamageShield::dealt_by(Objects::This).combat().effect(),
            )
            .with_text("Whenever this creature becomes blocked, prevent all combat damage that would be dealt by it this turn."),
        )
}
