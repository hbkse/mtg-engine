use crate::ids::LIGHTNING_DIADEM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lightning Diadem: Enchant creature
// When this Aura enters, it deals 2 damage to any target.
// Enchanted creature gets +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        LIGHTNING_DIADEM,
        "Lightning Diadem",
        "{5}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("When this Aura enters, it deals 2 damage to any target."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
}
