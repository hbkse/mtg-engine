use crate::helpers::*;
use crate::ids::SNAPSAIL_GLIDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Snapsail Glider: Metalcraft — This creature has flying as long as you control three or more artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SNAPSAIL_GLIDER,
        "Snapsail Glider",
        "{3}",
        &["Construct"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(self_static(
        metalcraft(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
}
