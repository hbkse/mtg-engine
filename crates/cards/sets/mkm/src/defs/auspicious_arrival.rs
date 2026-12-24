use crate::ids::AUSPICIOUS_ARRIVAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Auspicious Arrival: Target creature gets +2/+2 until end of turn. Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(AUSPICIOUS_ARRIVAL, "Auspicious Arrival", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, 2, 2), Effect::investigate()]),
    )
}
