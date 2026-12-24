use crate::helpers::*;
use crate::ids::TRAGIC_FALL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Tragic Fall: Target creature gets -3/-3 until end of turn.
// Hellbent — That creature gets -13/-13 until end of turn instead if you have no cards in hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRAGIC_FALL, "Tragic Fall", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::if_else(
            hellbent(),
            Effect::pump(0, -13, -13),
            Effect::pump(0, -3, -3),
        ),
    )
}
