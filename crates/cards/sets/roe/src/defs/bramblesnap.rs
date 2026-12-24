use crate::helpers::*;
use crate::ids::BRAMBLESNAP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Bramblesnap: Trample
// Tap an untapped creature you control: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRAMBLESNAP, "Bramblesnap", "{1}{G}", &["Elemental"], 1, 1)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(creatures_you_control().tapped(false), 1)],
                vec![],
                Effect::pump_self(1, 1),
            )
            .with_text(
                "Tap an untapped creature you control: This creature gets +1/+1 until end of turn.",
            ),
        )
}
