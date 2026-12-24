use crate::helpers::*;
use crate::ids::LEONIN_SURVEYOR;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Leonin Surveyor: Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// During your turn, this creature has first strike.
// Max speed — {3}, Exile this card from your graveyard: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEONIN_SURVEYOR,
        "Leonin Surveyor",
        "{1}{W}",
        &["Cat", "Scout"],
        2,
        2,
    )
    .with_ability(Ability::start_your_engines())
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
    .with_ability(Ability::max_speed(graveyard_ability(
        vec![mana("{3}"), Cost::ExileThis],
        Effect::draw(1),
        None,
        "Max speed — {3}, Exile this card from your graveyard: Draw a card.",
    )))
}
