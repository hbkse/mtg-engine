use crate::ids::CELESTIAL_JUDGMENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Together};

// Celestial Judgment: For each different power among creatures on the battlefield, choose a creature with that power. Destroy each creature not chosen this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CELESTIAL_JUDGMENT, "Celestial Judgment", "{4}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            // One of each power: as many as there are powers, all different.
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::creature(),
                count: Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::creature()),
                    what: Aggregate::DistinctPowers,
                },
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![Together::DifferentPowers],
            }
            .named("chosen"),
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().other_than(Objects::named("chosen")),
            )),
        ]),
    )
}
