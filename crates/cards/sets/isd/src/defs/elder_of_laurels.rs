use crate::helpers::*;
use crate::ids::ELDER_OF_LAURELS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Elder of Laurels: {3}{G}: Target creature gets +X/+X until end of turn, where X is the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELDER_OF_LAURELS, "Elder of Laurels", "{2}{G}", &["Human", "Advisor"], 2, 3)
        .with_ability(
            Ability::activated(
                vec![mana("{3}{G}")],
                vec![TargetSpec::creature()],
                Effect::Pump {
                    what: Objects::Target(0),
                    power: count(creatures_you_control()),
                    toughness: count(creatures_you_control()),
                },
            )
            .with_text("{3}{G}: Target creature gets +X/+X until end of turn, where X is the number of creatures you control."),
        )
}
