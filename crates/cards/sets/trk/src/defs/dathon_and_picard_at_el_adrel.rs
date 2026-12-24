use crate::helpers::*;
use crate::ids::DATHON_AND_PICARD_AT_EL_ADREL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Dathon and Picard at El-Adrel: Choose one —
// • Temba, His Arms Wide — Target creature gets +3/+3 and gains trample until end of turn.
// • Shaka, When the Walls Fell — Each opponent sacrifices a nontoken artifact or enchantment of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        DATHON_AND_PICARD_AT_EL_ADREL,
        "Dathon and Picard at El-Adrel",
        "{2}{G}",
    )
    .modal(vec![
        (
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 3, 3),
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            ]),
        ),
        (
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: artifact_or_enchantment().token(false),
                count: Amount::Fixed(1),
            },
        ),
    ])
}
