use crate::helpers::*;
use crate::ids::BEAST_WITHIN;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Beast Within: Destroy target permanent. Its controller creates a 3/3 green Beast creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BEAST_WITHIN, "Beast Within", "{2}{G}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            // Rule 608.2h: the controller as it last existed.
            Effect::create_tokens_for(
                PlayerRef::ControllerOfTarget(0),
                token("nph", token_ids::BEAST_3_3_GREEN),
                Amount::Fixed(1),
            ),
        ]),
    )
}
