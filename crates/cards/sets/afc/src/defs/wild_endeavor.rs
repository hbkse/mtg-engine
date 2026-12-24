use crate::helpers::*;
use crate::ids::WILD_ENDEAVOR;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Wild Endeavor: Roll two d4 and choose one result. Create a number of 3/3 green Beast creature tokens equal to that result. Then search your library for a number of basic land cards equal to the other result, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WILD_ENDEAVOR, "Wild Endeavor", "{4}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::roll_and_choose(2, 4, "that result", "the other result"),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("afc", token_ids::BEAST_3_3_GREEN),
                Amount::named("that result"),
            ),
            // Rule 701.23b: a player needn't find that many.
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::basic_land_card_in_library(),
                max: Amount::named("the other result"),
                together: vec![],
                destination: CardDestination::BattlefieldTapped,
            },
        ]),
    )
}
