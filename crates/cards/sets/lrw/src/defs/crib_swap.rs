use crate::helpers::*;
use crate::ids::CRIB_SWAP;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Crib Swap: Changeling (This card is every creature type.)
// Exile target creature. Its controller creates a 1/1 colorless Shapeshifter creature token with changeling.
// (Its controller as it last existed on the battlefield, rule 608.2h.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRIB_SWAP, "Crib Swap", "{2}{W}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Shapeshifter"])
        .with_keywords(&[Keyword::Changeling])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::CreateTokens {
                    player: PlayerRef::ControllerOfTarget(0),
                    token: Box::new(token("ecl", token_ids::SHAPESHIFTER_1_1_COLORLESS)),
                    count: Amount::Fixed(1),
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
            ]),
        )
}
