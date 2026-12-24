use crate::helpers::*;
use crate::ids::FOUNDRY_CHAMPION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Foundry Champion: When this creature enters, it deals damage to any target equal to the number of creatures you control.
// {R}: This creature gets +1/+0 until end of turn.
// {W}: This creature gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FOUNDRY_CHAMPION,
        "Foundry Champion",
        "{4}{R}{W}",
        &["Elemental", "Soldier"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(creatures_you_control()),
            },
        )
        .with_text("When this creature enters, it deals damage to any target equal to the number of creatures you control."),
    )
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
    .with_ability(
        Ability::activated(vec![mana("{W}")], vec![], Effect::pump_self(0, 1))
            .with_text("{W}: This creature gets +0/+1 until end of turn."),
    )
}
