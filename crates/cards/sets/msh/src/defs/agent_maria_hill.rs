use crate::ids::AGENT_MARIA_HILL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Agent Maria Hill: Whenever Agent Maria Hill becomes tapped to pay a teamwork cost, put a +1/+1 counter on her and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AGENT_MARIA_HILL,
        "Agent Maria Hill",
        "{W}",
        &["Human", "Spy", "Hero"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::tapped_for_teamwork(ObjectFilter::attached_self()),
            vec![],
            Effect::seq(vec![Effect::plus_one_counters_on_self(1), Effect::draw(1)]),
        )
        .with_text("Whenever Agent Maria Hill becomes tapped to pay a teamwork cost, put a +1/+1 counter on her and draw a card."),
    )
}
