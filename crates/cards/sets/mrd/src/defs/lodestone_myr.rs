use crate::helpers::*;
use crate::ids::LODESTONE_MYR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;

// Lodestone Myr: Trample
// Tap an untapped artifact you control: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LODESTONE_MYR, "Lodestone Myr", "{4}", &["Myr"], 2, 2)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(artifact().you_control(), 1)],
                vec![],
                Effect::pump_self(1, 1),
            )
            .with_text(
                "Tap an untapped artifact you control: This creature gets +1/+1 until end of turn.",
            ),
        )
}
