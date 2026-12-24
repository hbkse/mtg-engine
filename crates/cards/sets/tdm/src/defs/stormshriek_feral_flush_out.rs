use crate::helpers::*;
use crate::ids::STORMSHRIEK_FERAL_FLUSH_OUT;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};

// Stormshriek Feral: Flying, haste
// {1}{R}: This creature gets +1/+0 until end of turn.
// // Flush Out: Discard a card. If you do, draw two cards. (Then shuffle this card into its owner's library.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMSHRIEK_FERAL_FLUSH_OUT,
        "Stormshriek Feral",
        "{4}{R}",
        &["Dragon"],
        3,
        3,
    )
    .with_keywords(&[Flying, Haste])
    .with_ability(
        Ability::activated(vec![mana("{1}{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{1}{R}: This creature gets +1/+0 until end of turn."),
    )
    .with_omen(
        CardDefinition::sorcery(STORMSHRIEK_FERAL_FLUSH_OUT, "Flush Out", "{1}{R}")
            .with_subtypes(&["Omen"])
            .spell(
                vec![],
                Effect::seq(vec![
                    discard(1).named("discarded"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("discarded"),
                            n: 1,
                        },
                        Effect::draw(2),
                    ),
                ]),
            ),
    )
}
