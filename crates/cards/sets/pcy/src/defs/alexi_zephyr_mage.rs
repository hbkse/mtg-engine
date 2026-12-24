use crate::helpers::*;
use crate::ids::ALEXI_ZEPHYR_MAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Alexi, Zephyr Mage: {X}{U}, {T}, Discard two cards: Return X target creatures to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALEXI_ZEPHYR_MAGE,
        "Alexi, Zephyr Mage",
        "{3}{U}{U}",
        &["Human", "Spellshaper"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                mana("{X}{U}"),
                Cost::Tap,
                Cost::discard_cards(ObjectFilter::card_in_hand().you_own(), 2, vec![]),
            ],
            vec![TargetSpec::creature().exactly(Amount::X)],
            Effect::ReturnToHand(Objects::EachTarget),
        )
        .with_text(
            "{X}{U}, {T}, Discard two cards: Return X target creatures to their owners' hands.",
        ),
    )
}
