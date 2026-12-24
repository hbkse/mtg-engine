use crate::helpers::*;
use crate::ids::GENEROUS_GIFT;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Generous Gift: Destroy target permanent. Its controller creates a 3/3 green Elephant creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GENEROUS_GIFT, "Generous Gift", "{2}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            // Rule 608.2h: the controller as it last existed.
            Effect::create_tokens_for(
                PlayerRef::ControllerOfTarget(0),
                token("mh1", token_ids::ELEPHANT_3_3_GREEN),
                Amount::Fixed(1),
            ),
        ]),
    )
}
