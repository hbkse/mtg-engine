use crate::helpers::*;
use crate::ids::VAULT_21_HOUSE_GAMBIT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, Quantity,
    RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Vault 21: House Gambit: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Discard a card, then draw a card.
// III — Reveal up to five nonland cards from your hand. For each of those cards that has the same mana value as another card revealed this way, create a Treasure token.
pub fn card() -> CardDefinition {
    let revealed = || ObjectFilter::in_zone(FilterZone::Any).among(Objects::named("revealed"));
    CardDefinition::saga(VAULT_21_HOUSE_GAMBIT, "Vault 21: House Gambit", "{1}{R}")
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![],
                Effect::seq(vec![discard(1), Effect::draw(1)]),
            )
            .with_text("I, II — Discard a card, then draw a card."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Controller),
                        filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                        min: 0,
                        max: 5,
                        destination: CardDestination::Stay,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }
                    .named("revealed"),
                    Effect::Reveal(Objects::named("revealed")),
                    // Each revealed card with another of its mana value,
                    // counted first: the tokens are created together.
                    Effect::ForEachObject {
                        what: Objects::named("revealed"),
                        effect: Box::new(Effect::seq(vec![
                            Effect::call_amount(
                                "value",
                                Amount::Quantity {
                                    of: Objects::Affected,
                                    what: Quantity::ManaValue,
                                },
                            ),
                            Effect::when(
                                Condition::AmountAtLeast {
                                    amount: count(
                                        revealed().mana_value_amount(Amount::named("value")),
                                    ),
                                    n: 2,
                                },
                                Effect::call_amount(
                                    "matching",
                                    Amount::Plus(Box::new(Amount::named("matching")), 1),
                                ),
                            ),
                        ])),
                    },
                    Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("pip", token_ids::TREASURE),
                        Amount::named("matching"),
                    ),
                ]),
            )
            .with_text("III — Reveal up to five nonland cards from your hand. For each of those cards that has the same mana value as another card revealed this way, create a Treasure token."),
        )
}
