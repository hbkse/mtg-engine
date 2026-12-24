use crate::helpers::*;
use crate::ids::INDEBTED_SAMURAI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Indebted Samurai: Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
// Whenever a Samurai you control dies, you may put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INDEBTED_SAMURAI,
        "Indebted Samurai",
        "{3}{W}",
        &["Human", "Samurai"],
        2,
        3,
    )
    .with_ability(Ability::bushido(1))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().subtype("Samurai").you_control()),
            vec![],
            Effect::Optional {
                effect: Box::new(plus_one_counter(Objects::This)),
            },
        )
        .with_text(
            "Whenever a Samurai you control dies, you may put a +1/+1 counter on this creature.",
        ),
    )
}
