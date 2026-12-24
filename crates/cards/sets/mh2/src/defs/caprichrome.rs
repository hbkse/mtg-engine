use crate::ids::CAPRICHROME;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Caprichrome: Flash
// Vigilance
// Devour artifact 1 (As this creature enters, you may sacrifice any number of artifacts. It enters with that many +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CAPRICHROME, "Caprichrome", "{3}{W}", &["Goat"], 2, 2)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flash, Keyword::Vigilance])
        .with_ability(Ability::devour_quality(
            ObjectFilter::permanent().with_type(CardType::Artifact),
            1,
        ))
}
