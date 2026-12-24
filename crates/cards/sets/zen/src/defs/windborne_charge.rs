use crate::ids::WINDBORNE_CHARGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Windborne Charge: Two target creatures you control each get +2/+2 and gain flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WINDBORNE_CHARGE, "Windborne Charge", "{2}{W}{W}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::creature()
                .you_control()
                .different_from_target(0),
        ],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::pump(1, 2, 2),
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            Effect::gain_keyword(Objects::Target(1), Keyword::Flying),
        ]),
    )
}
