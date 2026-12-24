use crate::ids::DREAMSHACKLE_GEIST;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Dreamshackle Geist: Flying
// At the beginning of combat on your turn, choose up to one —
// • Tap target creature.
// • Target creature doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAMSHACKLE_GEIST,
        "Dreamshackle Geist",
        "{1}{U}{U}",
        &["Spirit"],
        3,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered_modal(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            None,
            vec![
                (
                    vec![TargetSpec::creature()],
                    Effect::Tap(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::creature()],
                    Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
                ),
            ],
            false,
        )
        .choosing_up_to()
        .with_text("At the beginning of combat on your turn, choose up to one —"),
    )
}
