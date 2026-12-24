use crate::ids::IROASS_BLESSING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Iroas's Blessing: Enchant creature you control
// When this Aura enters, it deals 4 damage to target creature or planeswalker an opponent controls.
// Enchanted creature gets +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        IROASS_BLESSING,
        "Iroas's Blessing",
        "{3}{R}",
        ObjectFilter::creature().you_control(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .with_type(CardType::Planeswalker)
                    .opponent_controls(),
            )],
            Effect::damage(4, 0),
        )
        .with_text("When this Aura enters, it deals 4 damage to target creature or planeswalker an opponent controls."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
}
