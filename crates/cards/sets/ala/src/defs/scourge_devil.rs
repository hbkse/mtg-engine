use crate::helpers::*;
use crate::ids::SCOURGE_DEVIL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Scourge Devil: When this creature enters, creatures you control get +1/+0 until end of turn.
// Unearth {2}{R} ({2}{R}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCOURGE_DEVIL, "Scourge Devil", "{4}{R}", &["Devil"], 3, 3)
        .with_ability(
            Ability::when_enters(Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            })
            .with_text(
                "When this creature enters, creatures you control get +1/+0 until end of turn.",
            ),
        )
        .with_ability(Ability::unearth("{2}{R}"))
}
