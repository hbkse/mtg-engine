use crate::ids::PRESS_FOR_ANSWERS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Press for Answers: Tap target creature. It doesn't untap during its controller's next untap step.
// Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PRESS_FOR_ANSWERS, "Press for Answers", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Tap(Objects::Target(0)),
            Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
            Effect::investigate(),
        ]),
    )
}
