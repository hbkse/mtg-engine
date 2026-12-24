use crate::helpers::*;
use crate::ids::VAULT_GUARDSMAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Vault Guardsman: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// When this creature enters, exile target artifact or creature an opponent controls until this creature leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAULT_GUARDSMAN,
        "Vault Guardsman",
        "{5}{W}",
        &["Human", "Advisor"],
        3,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Convoke])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                artifact_or_creature().opponent_controls(),
            )],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("When this creature enters, exile target artifact or creature an opponent controls until this creature leaves the battlefield."),
    )
}
