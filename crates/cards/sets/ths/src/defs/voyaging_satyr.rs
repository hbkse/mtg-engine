use crate::ids::VOYAGING_SATYR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Voyaging Satyr: {T}: Untap target land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOYAGING_SATYR,
        "Voyaging Satyr",
        "{1}{G}",
        &["Satyr", "Druid"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{T}: Untap target land."),
    )
}
