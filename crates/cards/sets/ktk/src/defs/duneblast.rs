use crate::ids::DUNEBLAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Duneblast: Choose up to one creature. Destroy the rest.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DUNEBLAST, "Duneblast", "{4}{W}{B}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }
            .named("chosen"),
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().other_than(Objects::named("chosen")),
            )),
        ]),
    )
}
