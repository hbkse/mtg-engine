use crate::helpers::*;
use crate::ids::KINDRED_DOMINANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Kindred Dominance: Choose a creature type. Destroy all creatures that aren't of the chosen type.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KINDRED_DOMINANCE, "Kindred Dominance", "{5}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCreatureType,
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().except(ObjectFilter::creature().chosen_type()),
            )),
        ]),
    )
}
