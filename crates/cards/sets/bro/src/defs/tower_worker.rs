use crate::helpers::*;
use crate::ids::TOWER_WORKER;
use mtg_engine_core::ability::Keyword::Reach;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Tower Worker: Reach
// {T}: Add {C}. If you control creatures named Mine Worker and Power Plant Worker, add {C}{C}{C} instead.
pub fn card() -> CardDefinition {
    let named = |name: &str| you_control_one(ObjectFilter::creature().named(name).you_control());
    CardDefinition::creature(
        TOWER_WORKER,
        "Tower Worker",
        "{3}",
        &["Assembly-Worker"],
        1,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Reach])
    .with_ability(tap_mana_ability(Effect::if_else(
        Condition::All(vec![named("Mine Worker"), named("Power Plant Worker")]),
        Effect::produce(mtg_engine_core::effect::ManaProduce::Fixed(vec![
            ManaType::Colorless;
            3
        ])),
        Effect::add_mana(ManaType::Colorless),
    )))
}
