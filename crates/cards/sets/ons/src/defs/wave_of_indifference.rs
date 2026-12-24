use crate::ids::WAVE_OF_INDIFFERENCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wave of Indifference: X target creatures can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WAVE_OF_INDIFFERENCE, "Wave of Indifference", "{X}{R}").spell(
        vec![TargetSpec::creature().exactly(Amount::X)],
        Effect::restrict(Objects::EachTarget, Restriction::CantBlock),
    )
}
