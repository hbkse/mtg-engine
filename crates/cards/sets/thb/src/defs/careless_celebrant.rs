use crate::ids::CARELESS_CELEBRANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Careless Celebrant: When this creature dies, it deals 2 damage to target creature or planeswalker an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CARELESS_CELEBRANT,
        "Careless Celebrant",
        "{1}{R}",
        &["Satyr", "Shaman"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached_self()),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .with_type(CardType::Planeswalker)
                    .opponent_controls(),
            )],
            Effect::damage(2, 0),
        )
        .with_text("When this creature dies, it deals 2 damage to target creature or planeswalker an opponent controls."),
    )
}
