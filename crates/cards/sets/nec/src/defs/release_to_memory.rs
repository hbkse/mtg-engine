use crate::helpers::*;
use crate::ids::RELEASE_TO_MEMORY;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Release to Memory: Exile target opponent's graveyard. For each creature card exiled this way, create a 1/1 colorless Spirit creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RELEASE_TO_MEMORY, "Release to Memory", "{3}{W}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard().controlled_by_target(0),
            ))
            .named("exiled"),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("nec", token_ids::SPIRIT_1_1_COLORLESS),
                count(
                    ObjectFilter::in_zone(FilterZone::Any)
                        .with_type(CardType::Creature)
                        .among(Objects::named("exiled")),
                ),
            ),
        ]),
    )
}
