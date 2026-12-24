use crate::helpers::*;
use crate::ids::HIT_THE_MOTHER_LODE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};

// Hit the Mother Lode: Discover 10. If the discovered card's mana value is less than 10, create a number of tapped Treasure tokens equal to the difference. (To discover 10, exile cards from the top of your library until you exile a nonland card with mana value 10 or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
pub fn card() -> CardDefinition {
    // Rule 701.57c: the discovered card ("discovered") as it was in exile.
    let its_mana_value = || Amount::Quantity {
        of: Objects::named("discovered"),
        what: Quantity::ManaValue,
    };
    let difference = || Amount::Minus(Box::new(Amount::Fixed(10)), Box::new(its_mana_value()));
    CardDefinition::sorcery(HIT_THE_MOTHER_LODE, "Hit the Mother Lode", "{4}{R}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::discover(PlayerRef::Controller, Amount::Fixed(10)).named("discovered"),
            Effect::when(
                Condition::All(vec![
                    Condition::AmountAtLeast {
                        amount: Amount::named("discovered"),
                        n: 1,
                    },
                    Condition::AmountAtLeast {
                        amount: difference(),
                        n: 1,
                    },
                ]),
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("lci", token_ids::TREASURE),
                    difference(),
                )
                .tokens_tapped(),
            ),
        ]),
    )
}
