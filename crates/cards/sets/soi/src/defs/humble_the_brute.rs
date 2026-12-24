use crate::ids::HUMBLE_THE_BRUTE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Humble the Brute: Destroy target creature with power 4 or greater.
// Investigate.(Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(HUMBLE_THE_BRUTE, "Humble the Brute", "{4}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::investigate(),
        ]),
    )
}
