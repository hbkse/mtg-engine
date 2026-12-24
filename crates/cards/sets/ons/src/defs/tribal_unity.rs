use crate::helpers::*;
use crate::ids::TRIBAL_UNITY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tribal Unity: Creatures of the creature type of your choice get +X/+X until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRIBAL_UNITY, "Tribal Unity", "{X}{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCreatureType,
            pump_by(
                Objects::Matching(ObjectFilter::creature().chosen_type()),
                Amount::X,
                Amount::X,
            ),
        ]),
    )
}
