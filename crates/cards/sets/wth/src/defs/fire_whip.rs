use crate::ids::FIRE_WHIP;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fire Whip: Enchant creature you control
// Enchanted creature has "{T}: This creature deals 1 damage to any target."
// Sacrifice this Aura: It deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FIRE_WHIP,
        "Fire Whip",
        "{1}{R}",
        ObjectFilter::creature().you_control(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("{T}: This creature deals 1 damage to any target."),
        ),
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("Sacrifice this Aura: It deals 1 damage to any target."),
    )
}
