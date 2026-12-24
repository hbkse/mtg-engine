use crate::helpers::*;
use crate::ids::SWELL_OF_COURAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Swell of Courage: Creatures you control get +2/+2 until end of turn.
// Reinforce X—{X}{W}{W} ({X}{W}{W}, Discard this card: Put X +1/+1 counters on target creature.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SWELL_OF_COURAGE, "Swell of Courage", "{3}{W}{W}")
        .spell(
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        )
        .with_ability(Ability::reinforce(Amount::X, "{X}{W}{W}"))
}
