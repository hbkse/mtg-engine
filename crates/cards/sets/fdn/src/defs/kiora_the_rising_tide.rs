use crate::helpers::*;
use crate::ids::KIORA_THE_RISING_TIDE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Kiora, the Rising Tide: When Kiora enters, draw two cards, then discard two cards. Threshold — Whenever Kiora attacks, if there are seven or more cards in your graveyard, you may create Scion of the Deep, a legendary 8/8 blue Octopus creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KIORA_THE_RISING_TIDE,
        "Kiora, the Rising Tide",
        "{2}{U}",
        &["Merfolk", "Noble"],
        3,
        2,
    )
    .legendary()
    .with_ability(Ability::when_enters(Effect::seq(vec![
        Effect::draw(2),
        discard_for(2, PlayerRef::Controller),
    ])).with_text("When Kiora enters, draw two cards, then discard two cards."))
    .with_ability(Ability::triggered_if(
        Trigger::this_attacks(),
        Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::card_in_graveyard().you_control()),
                what: Aggregate::Count,
            },
            n: 7,
        },
        vec![],
        Effect::Optional {
            effect: Box::new(Effect::create_tokens(
                token("fdn", token_ids::SCION_OF_THE_DEEP),
                1,
            )),
        },
    ).with_text("Threshold — Whenever Kiora attacks, if there are seven or more cards in your graveyard, you may create Scion of the Deep, a legendary 8/8 blue Octopus creature token."))
}
