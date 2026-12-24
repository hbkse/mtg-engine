use crate::helpers::*;
use crate::ids::KAYLAS_COMMAND;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::DoubleStrike;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Kayla's Command: Choose two —
// • Create a 2/2 colorless Construct artifact creature token.
// • Put a +1/+1 counter on a creature you control. It gains double strike until end of turn.
// • Search your library for a basic Plains card, reveal it, put it into your hand, then shuffle.
// • You gain 2 life and scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KAYLAS_COMMAND, "Kayla's Command", "{1}{W}{W}").modal_choose(
        2,
        false,
        vec![
            (
                vec![],
                Effect::create_tokens(token("bro", token_ids::CONSTRUCT_2_2_COLORLESS), 1),
            ),
            (
                vec![],
                Effect::seq(vec![
                    // No target: chosen as the mode resolves.
                    Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 1)
                        .named("chosen"),
                    plus_one_counter(Objects::named("chosen")),
                    Effect::gain_keyword(Objects::named("chosen"), DoubleStrike),
                ]),
            ),
            (
                vec![],
                Effect::search_library(
                    ObjectFilter::basic_land_card_in_library().subtype("Plains"),
                    1,
                    CardDestination::Hand,
                ),
            ),
            (
                vec![],
                Effect::seq(vec![Effect::gain_life(2), Effect::scry(2)]),
            ),
        ],
    )
}
