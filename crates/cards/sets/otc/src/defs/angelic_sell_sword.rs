use crate::helpers::*;
use crate::ids::ANGELIC_SELL_SWORD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Angelic Sell-Sword: Flying, vigilance
// Whenever this creature or another nontoken creature you control enters, create a 1/1 red Mercenary creature token with "{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery."
// Whenever this creature attacks, if its power is 6 or greater, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGELIC_SELL_SWORD,
        "Angelic Sell-Sword",
        "{4}{W}",
        &["Angel", "Mercenary"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            // This creature even when it's a token.
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                creatures_you_control().token(false),
            ])),
            vec![],
            create_mercenary(Amount::Fixed(1)),
        )
        .with_text("Whenever this creature or another nontoken creature you control enters, create a 1/1 red Mercenary creature token with \"{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery.\""),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::AmountAtLeast {
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
                n: 6,
            },
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever this creature attacks, if its power is 6 or greater, draw a card."),
    )
}
