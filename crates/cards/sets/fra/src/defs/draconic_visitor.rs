use crate::helpers::*;
use crate::ids::DRACONIC_VISITOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, Keyword::*, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Draconic Visitor: Flying. If one or more artifact tokens would be created under your control, that many 5/5 red Dragon creature tokens with flying are created instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRACONIC_VISITOR,
        "Draconic Visitor",
        "{3}{R}{R}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::TokensCreated {
            by: Who::You,
            what: Some(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact)),
        },
        instead: Instead::CreateTokens(Box::new(token("fra", token_ids::DRAGON_5_5_RED))),
    }))
}
