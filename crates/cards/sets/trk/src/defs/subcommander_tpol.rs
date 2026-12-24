use crate::helpers::*;
use crate::ids::SUBCOMMANDER_TPOL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Subcommander T'Pol: Flash
// When Subcommander T'Pol enters, choose one —
// • Counter target activated or triggered ability.
// • Tap up to one target artifact or creature. Put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUBCOMMANDER_TPOL,
        "Subcommander T'Pol",
        "{2}{U}",
        &["Vulcan", "Scientist"],
        3,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (vec![TargetSpec::stack_ability()], Effect::counter(0)),
                (
                    vec![TargetSpec::object(artifact_or_creature()).optional()],
                    tap_and_stun(Objects::Target(0)),
                ),
            ],
            false,
        )
        .with_text("When Subcommander T'Pol enters, choose one —"),
    )
}
