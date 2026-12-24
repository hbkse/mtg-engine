use crate::helpers::*;
use crate::ids::FLUTTERFOX;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Flutterfox: As long as you control an artifact or enchantment, this creature has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLUTTERFOX, "Flutterfox", "{1}{W}", &["Fox"], 2, 2).with_ability(
        Ability::as_long_as(
            control_at_least(artifact_or_enchantment(), 1),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Flying)),
            },
        ),
    )
}
