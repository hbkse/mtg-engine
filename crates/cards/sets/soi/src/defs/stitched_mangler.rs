use crate::ids::STITCHED_MANGLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Stitched Mangler: This creature enters tapped.
// When this creature enters, tap target creature an opponent controls. That creature doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STITCHED_MANGLER,
        "Stitched Mangler",
        "{2}{U}",
        &["Zombie", "Horror"],
        2,
        3,
    )
    .with_ability(Ability::enters_tapped())
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
            ]),
        )
        .with_text("When this creature enters, tap target creature an opponent controls. That creature doesn't untap during its controller's next untap step."),
    )
}
