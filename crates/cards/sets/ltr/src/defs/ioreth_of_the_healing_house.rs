use crate::ids::IORETH_OF_THE_HEALING_HOUSE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ioreth of the Healing House: {T}: Untap another target permanent.
// {T}: Untap two other target legendary creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IORETH_OF_THE_HEALING_HOUSE,
        "Ioreth of the Healing House",
        "{2}{U}",
        &["Human", "Cleric"],
        1,
        4,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent().other())],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{T}: Untap another target permanent."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![
                TargetSpec::object(
                    ObjectFilter::creature()
                        .supertype(Supertype::Legendary)
                        .other(),
                ),
                TargetSpec::object(
                    ObjectFilter::creature()
                        .supertype(Supertype::Legendary)
                        .other(),
                )
                .different_from_target(0),
            ],
            Effect::Untap(Objects::EachTarget),
        )
        .with_text("{T}: Untap two other target legendary creatures."),
    )
}
