use crate::ids::EYE_GOUGE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Eye Gouge: Target creature gets -1/-1 until end of turn. If it's a Cyclops, destroy it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EYE_GOUGE, "Eye Gouge", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, -1, -1),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::permanent().subtype("Cyclops"),
                },
                Effect::Destroy(Objects::Target(0)),
            ),
        ]),
    )
}
