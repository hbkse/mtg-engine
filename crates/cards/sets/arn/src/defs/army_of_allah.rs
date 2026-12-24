use crate::ids::ARMY_OF_ALLAH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Army of Allah: Attacking creatures get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARMY_OF_ALLAH, "Army of Allah", "{1}{W}{W}").spell(
        vec![],
        Effect::pump(
            Objects::Matching(ObjectFilter::creature().attacking()),
            2,
            0,
        ),
    )
}
