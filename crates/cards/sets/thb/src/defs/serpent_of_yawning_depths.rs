use crate::helpers::*;
use crate::ids::SERPENT_OF_YAWNING_DEPTHS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Serpent of Yawning Depths: Krakens, Leviathans, Octopuses, and Serpents you control can't be blocked except by Krakens, Leviathans, Octopuses, and Serpents.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERPENT_OF_YAWNING_DEPTHS,
        "Serpent of Yawning Depths",
        "{4}{U}{U}",
        &["Serpent"],
        6,
        6,
    )
    .also_type(CardType::Enchantment)
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::creature()
            .you_control()
            .with(Predicate::Subtype(strings(&[
                "Kraken",
                "Leviathan",
                "Octopus",
                "Serpent",
            ]))),
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature()
                .not_subtype("Kraken")
                .not_subtype("Leviathan")
                .not_subtype("Octopus")
                .not_subtype("Serpent"),
        ),
    }))
}
