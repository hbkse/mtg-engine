use crate::ids::DEEP_GOBLIN_SKULLTAKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Deep Goblin Skulltaker: Menace
// At the beginning of your end step, if you descended this turn, put a +1/+1 counter on this creature. (You descended if a permanent card was put into your graveyard from anywhere.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEP_GOBLIN_SKULLTAKER,
        "Deep Goblin Skulltaker",
        "{2}{B}",
        &["Goblin", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::descended_this_turn(),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("At the beginning of your end step, if you descended this turn, put a +1/+1 counter on this creature."),
    )
}
