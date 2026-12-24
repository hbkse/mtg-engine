use crate::helpers::*;
use crate::ids::CALL_THE_MOUNTAIN_CHOCOBO;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Call the Mountain Chocobo: Search your library for a Mountain card, reveal it, put it into your hand, then shuffle. Create a 2/2 green Bird creature token with "Whenever a land you control enters, this token gets +1/+0 until end of turn."
// Flashback {5}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        CALL_THE_MOUNTAIN_CHOCOBO,
        "Call the Mountain Chocobo",
        "{3}{R}",
    )
    .with_ability(Ability::flashback("{5}{R}"))
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library().subtype("Mountain"),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Hand,
            },
            Effect::create_tokens(token("fin", token_ids::BIRD_2_2_GREEN), 1),
        ]),
    )
}
