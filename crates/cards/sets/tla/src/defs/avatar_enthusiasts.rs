use crate::helpers::*;
use crate::ids::AVATAR_ENTHUSIASTS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Avatar Enthusiasts: Whenever another Ally you control enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVATAR_ENTHUSIASTS,
        "Avatar Enthusiasts",
        "{2}{W}",
        &["Human", "Peasant", "Ally"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            another_ally_enters(),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text(
            "Whenever another Ally you control enters, put a +1/+1 counter on this creature.",
        ),
    )
}
