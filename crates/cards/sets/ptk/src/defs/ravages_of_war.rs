use crate::ids::RAVAGES_OF_WAR;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ravages of War: Destroy all lands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RAVAGES_OF_WAR, "Ravages of War", "{3}{W}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent().with_type(CardType::Land),
        )),
    )
}
