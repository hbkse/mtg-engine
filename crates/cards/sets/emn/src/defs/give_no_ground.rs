use crate::ids::GIVE_NO_GROUND;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Give No Ground: Target creature gets +2/+6 until end of turn and can block any number of creatures this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GIVE_NO_GROUND, "Give No Ground", "{3}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 6),
            // Rule 509.1a.
            Effect::restrict(Objects::Target(0), Restriction::BlockAnyNumber),
        ]),
    )
}
