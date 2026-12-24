use crate::helpers::*;
use crate::ids::DIVINE_VISITATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Divine Visitation: If one or more creature tokens would be created under your control, that many 4/4 white Angel creature tokens with flying and vigilance are created instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DIVINE_VISITATION, "Divine Visitation", "{3}{W}{W}").with_ability(
        // Rule 614.1a.
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::TokensCreated {
                by: Who::You,
                what: Some(ObjectFilter::creature()),
            },
            instead: Instead::CreateTokens(Box::new(token(
                "grn",
                token_ids::ANGEL_4_4_WHITE_FLYING_VIGILANCE,
            ))),
        }),
    )
}
