use crate::helpers::*;
use crate::ids::BLOT_OUT_THE_SKY;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Blot Out the Sky: Create X tapped 2/1 white and black Inkling creature tokens with flying. If X is 6 or more, destroy all noncreature, nonland permanents.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLOT_OUT_THE_SKY, "Blot Out the Sky", "{X}{W}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("stx", token_ids::INKLING_2_1_WHITE_BLACK),
                Amount::X,
            )
            .tokens_tapped(),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: 6,
                },
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::permanent()
                        .not_type(CardType::Creature)
                        .not_type(CardType::Land),
                )),
            ),
        ]),
    )
}
