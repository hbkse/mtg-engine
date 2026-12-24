use crate::helpers::*;
use crate::ids::AEON_CHRONICLER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Aeon Chronicler: Aeon Chronicler's power and toughness are each equal to the number of cards in your hand.
// Suspend X—{X}{3}{U}. X can't be 0.
// Whenever a time counter is removed from this card while it's exiled, draw a card.
pub fn card() -> CardDefinition {
    let hand = || count(ObjectFilter::card_in_hand().you_own());
    CardDefinition::creature(
        AEON_CHRONICLER,
        "Aeon Chronicler",
        "{3}{U}{U}",
        &["Avatar"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: hand(),
            toughness: hand(),
        },
    ))
    .suspend_x("{X}{3}{U}")
    .with_ability(
        Ability::triggered_in_exile(
            Trigger::a_counter_removed(ObjectFilter::card_in_exile().this(), CounterKind::time()),
            None,
            vec![],
            Effect::draw(1),
        )
        .with_text(
            "Whenever a time counter is removed from this card while it's exiled, draw a card.",
        ),
    )
}
