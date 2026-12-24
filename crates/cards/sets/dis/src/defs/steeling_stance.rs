use crate::helpers::*;
use crate::ids::STEELING_STANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Steeling Stance: Creatures you control get +1/+1 until end of turn.
// Forecast — {W}, Reveal this card from your hand: Target creature gets +1/+1 until end of turn. (Activate only during your upkeep and only once each turn.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(STEELING_STANCE, "Steeling Stance", "{1}{W}{W}")
        .spell(
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().you_control()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_ability(Ability::forecast(
            vec![mana("{W}")],
            vec![TargetSpec::creature()],
            Effect::pump(0, 1, 1),
            "Forecast — {W}, Reveal this card from your hand: Target creature gets +1/+1 until end of turn. (Activate only during your upkeep and only once each turn.)",
        ))
}
