use crate::ids::NEEDLEBUG;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Needlebug: Flash
// Protection from artifacts
pub fn card() -> CardDefinition {
    CardDefinition::creature(NEEDLEBUG, "Needlebug", "{4}", &["Insect"], 2, 2)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
        ))
}
