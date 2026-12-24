use crate::helpers::*;
use crate::ids::ELVISH_HANDSERVANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Elvish Handservant: Whenever a player casts a Giant spell, you may put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_HANDSERVANT,
        "Elvish Handservant",
        "{G}",
        &["Elf", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().subtype("Giant")),
            vec![],
            Effect::Optional {
                effect: Box::new(plus_one_counter_on(Objects::This)),
            },
        )
        .with_text(
            "Whenever a player casts a Giant spell, you may put a +1/+1 counter on this creature.",
        ),
    )
}
