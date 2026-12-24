use crate::ids::BLACK_WIDOW_AGILE_AVENGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Black Widow, Agile Avenger: Menace
// Whenever an opponent draws their second card each turn, put a +1/+1 counter on Black Widow and you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLACK_WIDOW_AGILE_AVENGER,
        "Black Widow, Agile Avenger",
        "{1}{R}{W}",
        &["Human", "Spy", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::Opponent, Some(2)),
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(1),
                Effect::draw(1),
            ]),
        )
        .with_text("Whenever an opponent draws their second card each turn, put a +1/+1 counter on Black Widow and you draw a card."),
    )
}
