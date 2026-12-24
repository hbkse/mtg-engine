use crate::ids::LION_VULTURE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Lion Vulture: Flying (This creature can't be blocked except by creatures with flying or reach.)
// At the beginning of your end step, if an opponent lost life this turn, put a +1/+1 counter on this creature and draw a card. (Damage causes loss of life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LION_VULTURE,
        "Lion Vulture",
        "{3}{B}",
        &["Cat", "Bird"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::opponent_lost_life_this_turn(),
            vec![],
            Effect::seq(vec![Effect::plus_one_counters_on_self(1), Effect::draw(1)]),
        )
        .with_text("At the beginning of your end step, if an opponent lost life this turn, put a +1/+1 counter on this creature and draw a card."),
    )
}
