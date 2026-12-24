use crate::helpers::*;
use crate::ids::FLOWSTONE_SCULPTURE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Flowstone Sculpture: {2}, Discard a card: Put a +1/+1 counter on this creature or this creature gains flying, first strike, or trample. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    let gains = |keyword: Keyword| gains_keyword_indefinitely(Objects::This, keyword);
    CardDefinition::creature(
        FLOWSTONE_SCULPTURE,
        "Flowstone Sculpture",
        "{6}",
        &["Shapeshifter"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::DiscardCard],
            vec![],
            Effect::ChoiceOf(vec![
                Effect::plus_one_counters_on_self(1),
                gains(Keyword::Flying),
                gains(Keyword::FirstStrike),
                gains(Keyword::Trample),
            ]),
        )
        .with_text("{2}, Discard a card: Put a +1/+1 counter on this creature or this creature gains flying, first strike, or trample."),
    )
}
