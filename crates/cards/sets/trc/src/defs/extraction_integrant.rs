use crate::helpers::*;
use crate::ids::EXTRACTION_INTEGRANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Extraction Integrant: Artifact creatures you control have menace and "Whenever a creature blocks this creature, that creature gets -1/-1 until end of turn."
pub fn card() -> CardDefinition {
    // Itself too: it's an artifact creature.
    let artifact_creatures =
        || creatures_you_control().with(Predicate::Type(vec![CardType::Artifact]));
    CardDefinition::creature(
        EXTRACTION_INTEGRANT,
        "Extraction Integrant",
        "{1}{B}",
        &["Borg"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::grant(artifact_creatures(), Keyword::Menace))
    .with_ability(have(
        artifact_creatures(),
        Ability::triggered(
            // Rule 509.3d: once for each creature that blocks it.
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                by: None,
            },
            vec![],
            Effect::pump(Objects::Triggering, -1, -1),
        )
        .with_text(
            "Whenever a creature blocks this creature, that creature gets -1/-1 until end of turn.",
        ),
    ))
}
