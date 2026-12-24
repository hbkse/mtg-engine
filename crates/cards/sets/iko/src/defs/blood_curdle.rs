use crate::helpers::*;
use crate::ids::BLOOD_CURDLE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Blood Curdle: Destroy target creature. Put a menace counter on a creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLOOD_CURDLE, "Blood Curdle", "{3}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 1)
                .named("chosen"),
            put_counters(Objects::named("chosen"), named("menace"), 1),
        ]),
    )
}
