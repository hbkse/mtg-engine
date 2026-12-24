use crate::helpers::*;
use crate::ids::BRAWN_AMADEUS_CHO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Brawn, Amadeus Cho: When Brawn enters, draw a card.
// Power-up — {4}{G/U}: Put a +1/+1 counter on Brawn for each card in your hand. (Activate each power-up ability only once. Reduce the cost by his mana cost if he entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRAWN_AMADEUS_CHO,
        "Brawn, Amadeus Cho",
        "{1}{G/U}",
        &["Gamma", "Scientist", "Hero"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When Brawn enters, draw a card."),
    )
    .with_ability(
        Ability::power_up(
            vec![mana("{4}{G/U}")],
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: cards_in_your_hand(),
            },
        )
        .with_text("Power-up — {4}{G/U}: Put a +1/+1 counter on Brawn for each card in your hand."),
    )
}
