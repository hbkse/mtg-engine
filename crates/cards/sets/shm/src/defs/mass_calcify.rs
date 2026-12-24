use crate::ids::MASS_CALCIFY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Mass Calcify: Destroy all nonwhite creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MASS_CALCIFY, "Mass Calcify", "{5}{W}{W}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::creature().not_color(Color::White),
        )),
    )
}
