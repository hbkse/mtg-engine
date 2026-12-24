use crate::helpers::*;
use crate::ids::RELEASE_THE_GREMLINS;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Release the Gremlins: Destroy X target artifacts. Create X 2/2 red Gremlin creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RELEASE_THE_GREMLINS, "Release the Gremlins", "{X}{X}{R}").spell(
        vec![
            TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact))
                .exactly(Amount::X),
        ],
        Effect::seq(vec![
            Effect::Destroy(Objects::EachTarget),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("aer", token_ids::GREMLIN_2_2_RED),
                Amount::X,
            ),
        ]),
    )
}
