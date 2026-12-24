use crate::helpers::*;
use crate::ids::AMBROSIA_WHITEHEART;
use mtg_engine_core::ability::{Ability, Keyword::Flash};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Ambrosia Whiteheart: Flash
// When Ambrosia Whiteheart enters, you may return another permanent you control to its owner's hand.
// Landfall — Whenever a land you control enters, Ambrosia Whiteheart gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AMBROSIA_WHITEHEART,
        "Ambrosia Whiteheart",
        "{1}{W}",
        &["Bird"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Flash])
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::permanent().you_control().other(),
                    1,
                ).named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ])),
        })
        .with_text("When Ambrosia Whiteheart enters, you may return another permanent you control to its owner's hand."),
    )
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::pump_self(1, 0))
            .with_text("Landfall — Whenever a land you control enters, Ambrosia Whiteheart gets +1/+0 until end of turn."),
    )
}
