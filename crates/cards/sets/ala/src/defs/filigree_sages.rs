use crate::helpers::*;
use crate::ids::FILIGREE_SAGES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Filigree Sages: {2}{U}: Untap target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FILIGREE_SAGES,
        "Filigree Sages",
        "{3}{U}",
        &["Vedalken", "Wizard"],
        2,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{2}{U}: Untap target artifact."),
    )
}
