use crate::ids::AVENGING_ARROW;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Avenging Arrow: Destroy target creature that dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AVENGING_ARROW, "Avenging Arrow", "{2}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().that_dealt_damage_this_turn(),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
