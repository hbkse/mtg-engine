use crate::ids::RUINATION;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ruination: Destroy all nonbasic lands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RUINATION, "Ruination", "{3}{R}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .not_supertype(Supertype::Basic),
        )),
    )
}
