use crate::helpers::*;
use crate::ids::HARU_HIDDEN_TALENT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Haru, Hidden Talent: Whenever another Ally you control enters, earthbend 1. (Target land you control becomes a 0/0 creature with haste that's still a land. Put a +1/+1 counter on it. When it dies or is exiled, return it to the battlefield tapped.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARU_HIDDEN_TALENT,
        "Haru, Hidden Talent",
        "{1}{G}",
        &["Human", "Peasant", "Ally"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            another_ally_enters(),
            vec![land_you_control()],
            Effect::earthbend(0, 1),
        )
        .with_text("Whenever another Ally you control enters, earthbend 1. (Target land you control becomes a 0/0 creature with haste that's still a land. Put a +1/+1 counter on it. When it dies or is exiled, return it to the battlefield tapped.)"),
    )
}
