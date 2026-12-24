use crate::helpers::*;
use crate::ids::SKYSOVEREIGN_CONSUL_FLAGSHIP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Skysovereign, Consul Flagship: Flying
// Whenever Skysovereign enters or attacks, it deals 3 damage to target creature or planeswalker an opponent controls.
// Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SKYSOVEREIGN_CONSUL_FLAGSHIP, "Skysovereign, Consul Flagship", "{5}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![TargetSpec::object(
                    creature_or_planeswalker().opponent_controls(),
                )],
                Effect::damage(3, 0),
            )
            .with_text("Whenever Skysovereign enters or attacks, it deals 3 damage to target creature or planeswalker an opponent controls."),
        )
        .with_ability(Ability::crew(3))
}
