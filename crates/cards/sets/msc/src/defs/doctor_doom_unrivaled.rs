use crate::helpers::*;
use crate::ids::DOCTOR_DOOM_UNRIVALED;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Doctor Doom, Unrivaled: Lifelink
// {T}: You draw a card and lose 1 life. Then if your library has no cards in it, you win the game. (You win even if you have 0 life or didn't draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOCTOR_DOOM_UNRIVALED,
        "Doctor Doom, Unrivaled",
        "{2}{B}{B}",
        &["Human", "Sorcerer", "Villain"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                lose(1, PlayerRef::Controller),
                Effect::when(
                    Condition::AmountEquals {
                        amount: count(ObjectFilter::card_in_library().you_control()),
                        n: 0,
                    },
                    Effect::win_the_game(),
                ),
            ]),
        )
        .with_text("{T}: You draw a card and lose 1 life. Then if your library has no cards in it, you win the game."),
    )
}
