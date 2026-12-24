use crate::ids::MYR_CUSTODIAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};

// Myr Custodian: When this creature enters, scry 2. Then each opponent may scry 1. (To scry X, a player looks at the top X cards of their library, then puts any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYR_CUSTODIAN, "Myr Custodian", "{3}", &["Myr"], 2, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::scry(2),
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::scry(1)),
                    }),
                },
            ]))
            .with_text("When this creature enters, scry 2. Then each opponent may scry 1."),
        )
}
