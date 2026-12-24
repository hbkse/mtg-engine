use crate::ids::IMI_STATUE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::target::ObjectFilter;

// Imi Statue: Players can't untap more than one artifact during their untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(IMI_STATUE, "Imi Statue", "{3}").with_ability(Ability::Static(
        StaticAbility::UntapLimit {
            who: Who::Any,
            filter: ObjectFilter::permanent().with_type(CardType::Artifact),
            max: 1,
        },
    ))
}
