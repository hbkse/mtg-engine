use crate::ids::GUIDING_BOLT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Guiding Bolt: Destroy target creature with power 4 or greater.
// Scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(GUIDING_BOLT, "Guiding Bolt", "{2}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
        Effect::seq(vec![Effect::Destroy(Objects::Target(0)), Effect::scry(2)]),
    )
}
