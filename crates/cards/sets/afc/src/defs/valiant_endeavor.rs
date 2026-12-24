use crate::helpers::*;
use crate::ids::VALIANT_ENDEAVOR;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Valiant Endeavor: Roll two d6 and choose one result. Destroy each creature with power greater than or equal to that result. Then create a number of 2/2 white Knight creature tokens with vigilance equal to the other result.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VALIANT_ENDEAVOR, "Valiant Endeavor", "{4}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::roll_and_choose(2, 6, "that result", "the other result"),
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().min_power_amount(Amount::named("that result")),
            )),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("afc", token_ids::KNIGHT_2_2_WHITE_VIGILANCE),
                Amount::named("the other result"),
            ),
        ]),
    )
}
