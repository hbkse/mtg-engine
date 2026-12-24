use crate::helpers::*;
use crate::ids::WAR_FLARE;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// War Flare: Creatures you control get +2/+1 until end of turn. Untap those creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WAR_FLARE, "War Flare", "{2}{R}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::call("remembered", Objects::Matching(creatures_you_control())),
            Effect::Pump {
                what: Objects::named("remembered"),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(1),
            },
            Effect::Untap(Objects::named("remembered")),
        ]),
    )
}
