use crate::helpers::*;
use crate::ids::SYLVAN_SAFEKEEPER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sylvan Safekeeper: Sacrifice a land: Target creature you control gains shroud until end of turn. (It can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYLVAN_SAFEKEEPER,
        "Sylvan Safekeeper",
        "{G}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            vec![TargetSpec::object(creatures_you_control())],
            Effect::gain_keyword(Objects::Target(0), Keyword::Shroud),
        )
        .with_text("Sacrifice a land: Target creature you control gains shroud until end of turn."),
    )
}
