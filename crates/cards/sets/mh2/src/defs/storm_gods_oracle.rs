use crate::helpers::mana;
use crate::ids::STORM_GODS_ORACLE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Storm God's Oracle: {1}: This creature gets +1/-1 until end of turn.
// When this creature dies, it deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORM_GODS_ORACLE,
        "Storm God's Oracle",
        "{1}{U}{R}",
        &["Human", "Shaman"],
        1,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::activated(vec![mana("{1}")], vec![], Effect::pump_self(1, -1))
            .with_text("{1}: This creature gets +1/-1 until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::any_target()],
            Effect::damage(3, 0),
        )
        .with_text("When this creature dies, it deals 3 damage to any target."),
    )
}
