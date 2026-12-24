use crate::helpers::*;
use crate::ids::URSAPINE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ursapine: {G}: Target creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(URSAPINE, "Ursapine", "{3}{G}{G}", &["Beast"], 3, 3).with_ability(
        Ability::activated(
            vec![mana("{G}")],
            vec![TargetSpec::creature()],
            Effect::pump(0, 1, 1),
        )
        .with_text("{G}: Target creature gets +1/+1 until end of turn."),
    )
}
