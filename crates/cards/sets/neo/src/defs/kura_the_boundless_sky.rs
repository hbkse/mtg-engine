use crate::helpers::*;
use crate::ids::KURA_THE_BOUNDLESS_SKY;
use crate::token_ids;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Deathtouch, Flying},
    Trigger,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Kura, the Boundless Sky: Flying, deathtouch
// When Kura dies, choose one —
// • Search your library for up to three land cards, reveal them, put them into your hand, then shuffle.
// • Create an X/X green Spirit creature token, where X is the number of lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KURA_THE_BOUNDLESS_SKY,
        "Kura, the Boundless Sky",
        "{3}{G}{G}",
        &["Dragon", "Spirit"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Flying, Deathtouch])
    .with_ability(
        Ability::triggered_modal(
            Trigger::dies(ObjectFilter::attached_self()),
            None,
            vec![
                (
                    vec![],
                    Effect::search_library(
                        ObjectFilter::card_in_library().with_type(CardType::Land),
                        3,
                        CardDestination::Hand,
                    ),
                ),
                (
                    vec![],
                    Effect::sized_tokens(
                        token("neo", token_ids::SPIRIT_X_X_GREEN),
                        Amount::Fixed(1),
                        count(ObjectFilter::permanent().with_type(CardType::Land).you_control()),
                    ),
                ),
            ],
            false,
        )
        .with_text("When Kura dies, choose one —\n• Search your library for up to three land cards, reveal them, put them into your hand, then shuffle.\n• Create an X/X green Spirit creature token, where X is the number of lands you control."),
    )
}
