use crate::ids::DREAM_THIEF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Dream Thief: Flying
// When this creature enters, draw a card if you've cast another blue spell this turn.
pub fn card() -> CardDefinition {
    let blue_cast_this_turn = |n: i32| Condition::AmountAtLeast {
        amount: Amount::spells_cast_this_turn(ObjectFilter::spell().color(Color::Blue)),
        n,
    };
    CardDefinition::creature(
        DREAM_THIEF,
        "Dream Thief",
        "{2}{U}",
        &["Faerie", "Rogue"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            // Checked as the ability resolves. "Another": this creature's
            // own cast counts (it's blue) when you cast it (601.2a).
            Effect::when(
                Condition::Any(vec![
                    Condition::All(vec![Condition::YouCastIt, blue_cast_this_turn(2)]),
                    Condition::All(vec![
                        Condition::Not(Box::new(Condition::YouCastIt)),
                        blue_cast_this_turn(1),
                    ]),
                ]),
                Effect::draw(1),
            ),
        )
        .with_text(
            "When this creature enters, draw a card if you've cast another blue spell this turn.",
        ),
    )
}
