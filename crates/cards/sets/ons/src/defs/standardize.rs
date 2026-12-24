use crate::helpers::*;
use crate::ids::STANDARDIZE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Standardize: Choose a creature type other than Wall. Each creature becomes that type until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STANDARDIZE, "Standardize", "{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::choose_creature_type_other_than(&["Wall"]),
            become_the_chosen_type(Objects::Matching(ObjectFilter::creature())),
        ]),
    )
}
