use crate::ids::GUAN_YUS_1_000_LI_MARCH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Guan Yu's 1,000-Li March: Destroy all tapped creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        GUAN_YUS_1_000_LI_MARCH,
        "Guan Yu's 1,000-Li March",
        "{4}{W}{W}",
    )
    .spell(
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::creature().tapped(true))),
    )
}
