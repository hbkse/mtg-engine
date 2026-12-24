use crate::ids::NUCLEAR_FALLOUT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;

// Nuclear Fallout: Each creature gets twice -X/-X until end of turn. Each player gets X rad counters.
pub fn card() -> CardDefinition {
    let twice_minus_x = || Amount::Scaled(Box::new(Amount::X), -2);
    CardDefinition::sorcery(NUCLEAR_FALLOUT, "Nuclear Fallout", "{X}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: twice_minus_x(),
                toughness: twice_minus_x(),
            },
            Effect::rad_counters(PlayerRef::EachPlayer, Amount::X),
        ]),
    )
}
