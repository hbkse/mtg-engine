use crate::helpers::*;
use crate::ids::BLOODSWORN_STEWARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Bloodsworn Steward: Flying
// Commander creatures you control get +2/+2 and have haste.
pub fn card() -> CardDefinition {
    // Rule 903.3: any commander you control, whoever's it is; outside a
    // Commander game there is none.
    let commanders = || creatures_you_control().commander();
    CardDefinition::creature(
        BLOODSWORN_STEWARD,
        "Bloodsworn Steward",
        "{2}{R}{R}",
        &["Vampire", "Knight"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::anthem(commanders(), 2, 2))
    .with_ability(Ability::grant(commanders(), Keyword::Haste))
}
