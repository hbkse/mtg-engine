use crate::helpers::*;
use crate::ids::MINE_WORKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Mine Worker: {T}: You gain 1 life. If you control creatures named Power Plant Worker and Tower Worker, you gain 3 life instead.
pub fn card() -> CardDefinition {
    let named = |name: &str| you_control_one(ObjectFilter::creature().named(name).you_control());
    CardDefinition::creature(
        MINE_WORKER,
        "Mine Worker",
        "{2}",
        &["Assembly-Worker"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::if_else(
                mtg_engine_core::effect::Condition::All(vec![
                    named("Power Plant Worker"),
                    named("Tower Worker"),
                ]),
                Effect::gain_life(3),
                Effect::gain_life(1),
            ),
        )
        .with_text("{T}: You gain 1 life. If you control creatures named Power Plant Worker and Tower Worker, you gain 3 life instead."),
    )
}
