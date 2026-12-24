use crate::ids::DEFENSIVE_MANEUVERS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Defensive Maneuvers: Creatures of the creature type of your choice get +0/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEFENSIVE_MANEUVERS, "Defensive Maneuvers", "{3}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCreatureType,
            Effect::pump(
                Objects::Matching(ObjectFilter::creature().chosen_type()),
                0,
                4,
            ),
        ]),
    )
}
