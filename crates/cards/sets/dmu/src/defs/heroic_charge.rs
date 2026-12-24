use crate::helpers::*;
use crate::ids::HEROIC_CHARGE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};

// Heroic Charge: Kicker {1}{R} (You may pay an additional {1}{R} as you cast this spell.)
// Creatures you control get +2/+1 until end of turn. If this spell was kicked, those creatures also gain trample until end of turn.
pub fn card() -> CardDefinition {
    // Rule 611.2c: the creatures are those you control as it resolves.
    CardDefinition::instant(HEROIC_CHARGE, "Heroic Charge", "{2}{W}{W}")
        .with_ability(Ability::kicker("{1}{R}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Matching(creatures_you_control()),
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(1),
                },
                Effect::when(
                    Condition::Kicked,
                    Effect::gain_keyword(
                        Objects::Matching(creatures_you_control()),
                        Keyword::Trample,
                    ),
                ),
            ]),
        )
}
