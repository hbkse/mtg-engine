use crate::ids::BLOODSTONE_GOBLIN;
use mtg_engine_core::ability::{Ability, Keyword, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Bloodstone Goblin: Whenever you cast a spell, if that spell was kicked, this creature gets +1/+1 and gains menace until end of turn. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODSTONE_GOBLIN,
        "Bloodstone Goblin",
        "{1}{R}",
        &["Goblin", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::casts(Who::You, ObjectFilter::spell().kicked()),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 1),
                Effect::gain_keyword(Objects::This, Keyword::Menace),
            ]),
        )
        .with_text("Whenever you cast a spell, if that spell was kicked, this creature gets +1/+1 and gains menace until end of turn."),
    )
}
