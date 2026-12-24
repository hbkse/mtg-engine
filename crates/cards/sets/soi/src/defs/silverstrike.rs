use crate::ids::SILVERSTRIKE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Silverstrike: Destroy target attacking creature. You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SILVERSTRIKE, "Silverstrike", "{3}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(3),
        ]),
    )
}
