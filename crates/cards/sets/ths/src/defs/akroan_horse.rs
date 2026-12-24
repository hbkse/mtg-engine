use crate::helpers::*;
use crate::ids::AKROAN_HORSE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Akroan Horse: Defender
// When this creature enters, an opponent gains control of it.
// At the beginning of your upkeep, each opponent creates a 1/1 white Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AKROAN_HORSE, "Akroan Horse", "{4}", &["Horse"], 0, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::when_enters(Effect::GainControl {
                what: Objects::This,
                player: PlayerRef::EachOpponent,
                until_end_of_turn: false,
            })
            .with_text("When this creature enters, an opponent gains control of it."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::EachOpponent,
                    token("ths", crate::token_ids::SOLDIER_1_1_WHITE),
                    Amount::Fixed(1),
                ),
            )
            .with_text("At the beginning of your upkeep, each opponent creates a 1/1 white Soldier creature token."),
        )
}
