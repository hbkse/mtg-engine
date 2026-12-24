use crate::helpers::*;
use crate::ids::GO_FOR_BLOOD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Go for Blood: Target creature you control fights target creature you don't control.
// Cycling {1}
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GO_FOR_BLOOD, "Go for Blood", "{1}{R}")
        .with_ability(Ability::cycling("{1}"))
        .spell(
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::object(opponents_creature()),
            ],
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        )
}
