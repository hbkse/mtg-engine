use crate::helpers::*;
use crate::ids::HAMPERING_SNARE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Hampering Snare: Creatures your opponents control get -2/-0 until end of turn.
// Cycling {2}
pub fn card() -> CardDefinition {
    CardDefinition::instant(HAMPERING_SNARE, "Hampering Snare", "{1}{U}")
        .with_ability(Ability::cycling("{2}"))
        .spell(
            vec![],
            Effect::Pump {
                what: Objects::Matching(opponents_creatures()),
                power: Amount::Fixed(-2),
                toughness: Amount::Fixed(0),
            },
        )
}
