use crate::helpers::*;
use crate::ids::DEAD_OF_WINTER;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dead of Winter: All nonsnow creatures get -X/-X until end of turn, where X is the number of snow permanents you control.
pub fn card() -> CardDefinition {
    let minus_x = || {
        Amount::Scaled(
            Box::new(count(
                ObjectFilter::permanent()
                    .supertype(Supertype::Snow)
                    .you_control(),
            )),
            -1,
        )
    };
    CardDefinition::sorcery(DEAD_OF_WINTER, "Dead of Winter", "{2}{B}").spell(
        vec![],
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature().not_supertype(Supertype::Snow)),
            power: minus_x(),
            toughness: minus_x(),
        },
    )
}
