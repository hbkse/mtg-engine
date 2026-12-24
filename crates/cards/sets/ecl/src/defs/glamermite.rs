use crate::ids::GLAMERMITE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Glamermite: Flash
// Flying
// When this creature enters, choose one —
// • Tap target creature.
// • Untap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLAMERMITE,
        "Glamermite",
        "{2}{U}",
        &["Faerie", "Rogue"],
        2,
        2,
    )
    .with_keywords(&[Flash, Flying])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::creature()],
                    Effect::Tap(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::creature()],
                    Effect::Untap(Objects::Target(0)),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Tap target creature.\n• Untap target creature."),
    )
}
