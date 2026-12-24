use crate::helpers::*;
use crate::ids::TRIUMPH_OF_THE_HORDES;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Triumph of the Hordes: Until end of turn, creatures you control get +1/+1 and gain trample and infect. (Creatures with infect deal damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
pub fn card() -> CardDefinition {
    // Rule 611.2c: the creatures you control as this resolves.
    let yours = || Objects::Matching(creatures_you_control());
    CardDefinition::sorcery(TRIUMPH_OF_THE_HORDES, "Triumph of the Hordes", "{2}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: yours(),
                power: mtg_engine_core::effect::Amount::Fixed(1),
                toughness: mtg_engine_core::effect::Amount::Fixed(1),
            },
            Effect::gain_keyword(yours(), Keyword::Trample),
            Effect::gain_keyword(yours(), Keyword::Infect),
        ]),
    )
}
