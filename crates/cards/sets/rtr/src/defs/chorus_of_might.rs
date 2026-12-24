use crate::helpers::*;
use crate::ids::CHORUS_OF_MIGHT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Chorus of Might: Until end of turn, target creature gets +1/+1 for each creature you control and gains trample.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHORUS_OF_MIGHT, "Chorus of Might", "{3}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Target(0),
                power: count(creatures_you_control()),
                toughness: count(creatures_you_control()),
            },
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
        ]),
    )
}
