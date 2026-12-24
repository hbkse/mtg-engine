use crate::helpers::*;
use crate::ids::DRILL_SKIMMER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;

// Drill-Skimmer: Flying
// This creature has shroud as long as you control another artifact creature. (It can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DRILL_SKIMMER, "Drill-Skimmer", "{4}", &["Thopter"], 2, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::as_long_as(
            control_at_least(
                ObjectFilter::creature()
                    .with(Predicate::Type(vec![CardType::Artifact]))
                    .other(),
                1,
            ),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Shroud)),
            },
        ))
}
