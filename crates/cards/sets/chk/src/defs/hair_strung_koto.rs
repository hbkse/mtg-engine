use crate::helpers::*;
use crate::ids::HAIR_STRUNG_KOTO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Hair-Strung Koto: Tap an untapped creature you control: Target player mills a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HAIR_STRUNG_KOTO, "Hair-Strung Koto", "{6}").with_ability(
        Ability::activated(
            vec![Cost::tap_matching(creatures_you_control(), 1)],
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Tap an untapped creature you control: Target player mills a card."),
    )
}
