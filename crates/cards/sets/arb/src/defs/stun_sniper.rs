use crate::helpers::*;
use crate::ids::STUN_SNIPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Stun Sniper: {1}, {T}: This creature deals 1 damage to target creature. Tap that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STUN_SNIPER,
        "Stun Sniper",
        "{R}{W}",
        &["Human", "Archer"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![Effect::damage(1, 0), Effect::Tap(Objects::Target(0))]),
        )
        .with_text("{1}, {T}: This creature deals 1 damage to target creature. Tap that creature."),
    )
}
