use crate::helpers::*;
use crate::ids::TANNUK_MEMORIAL_ENSIGN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};

// Tannuk, Memorial Ensign: Landfall — Whenever a land you control enters, Tannuk deals 1 damage to each opponent. If this is the second time this ability has resolved this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TANNUK_MEMORIAL_ENSIGN,
        "Tannuk, Memorial Ensign",
        "{1}{R}{G}",
        &["Kavu", "Pilot"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::seq(vec![
                damage_each_opponent(1),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::ThisAbilityResolutionsThisTurn,
                        n: 2,
                    },
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("Landfall — Whenever a land you control enters, Tannuk deals 1 damage to each opponent. If this is the second time this ability has resolved this turn, draw a card."),
    )
}
