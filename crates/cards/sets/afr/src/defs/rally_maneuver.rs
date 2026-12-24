use crate::ids::RALLY_MANEUVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rally Maneuver: Target creature gets +2/+0 and gains first strike until end of turn. Up to one other target creature gets +0/+2 and gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RALLY_MANEUVER, "Rally Maneuver", "{2}{W}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(ObjectFilter::creature().other_than_target(0)).optional(),
        ],
        Effect::seq(vec![
            Effect::pump(0, 2, 0),
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
            Effect::pump(1, 0, 2),
            Effect::gain_keyword(Objects::Target(1), Keyword::Lifelink),
        ]),
    )
}
