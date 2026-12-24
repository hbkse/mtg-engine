use crate::ids::JACES_SCRUTINY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Jace's Scrutiny: Target creature gets -4/-0 until end of turn.
// Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(JACES_SCRUTINY, "Jace's Scrutiny", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, -4, 0), Effect::investigate()]),
    )
}
