use crate::ids::THE_FACE_OF_BOE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// The Face of Boe: {T}: You may cast a spell with suspend from your hand. If you do, pay its suspend cost rather than its mana cost. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_FACE_OF_BOE,
        "The Face of Boe",
        "{1}{U}{R}{W}",
        &["Alien", "Advisor"],
        0,
        4,
    )
    .legendary()
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::Tap],
            vec![],
            Effect::may_cast(
                Objects::Matching(ObjectFilter::card_in_hand().you_control()),
                false,
            )
            .for_its_suspend_cost(),
        )
        .with_text("{T}: You may cast a spell with suspend from your hand. If you do, pay its suspend cost rather than its mana cost. Activate only as a sorcery."),
    )
}
