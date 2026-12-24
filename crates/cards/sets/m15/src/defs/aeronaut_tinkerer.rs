use crate::helpers::*;
use crate::ids::AERONAUT_TINKERER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Aeronaut Tinkerer: This creature has flying as long as you control an artifact. (It can't be blocked except by creatures with flying or reach.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AERONAUT_TINKERER,
        "Aeronaut Tinkerer",
        "{2}{U}",
        &["Human", "Artificer"],
        2,
        3,
    )
    .with_ability(Ability::as_long_as(
        control_at_least(ObjectFilter::permanent().with_type(CardType::Artifact), 1),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Flying)),
        },
    ))
}
