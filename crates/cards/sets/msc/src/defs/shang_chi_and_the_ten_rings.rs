use crate::ids::SHANG_CHI_AND_THE_TEN_RINGS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Shang-Chi and the Ten Rings: First strike. Whenever you draw a card, put a +1/+1 counter on Shang-Chi.
// When the tenth +1/+1 counter is put on Shang-Chi, you draw five cards and gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHANG_CHI_AND_THE_TEN_RINGS,
        "Shang-Chi and the Ten Rings",
        "{1}{W}{U}",
        &["Human", "Warrior", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you draw a card, put a +1/+1 counter on Shang-Chi."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::nth_counter_put(ObjectFilter::attached_self(), CounterKind::PlusOnePlusOne, 10),
            vec![],
            Effect::seq(vec![Effect::draw(5), Effect::gain_life(5)]),
        )
        .with_text("When the tenth +1/+1 counter is put on Shang-Chi, you draw five cards and gain 5 life."),
    )
}
