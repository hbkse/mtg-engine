use crate::helpers::*;
use crate::ids::ELEPHANT_MANDRILL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Elephant-Mandrill: Reach
// When this creature enters, each player creates a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// At the beginning of combat on your turn, this creature gets +1/+1 until end of turn for each artifact your opponents control.
pub fn card() -> CardDefinition {
    let artifacts = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .opponent_controls(),
        )
    };

    CardDefinition::creature(
        ELEPHANT_MANDRILL,
        "Elephant-Mandrill",
        "{2}{G}",
        &["Elephant", "Monkey"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::create_tokens_for(
                    PlayerRef::ThatPlayer,
                    token("tla", token_ids::FOOD),
                    Amount::Fixed(1),
                )),
            },
        )
        .with_text("When this creature enters, each player creates a Food token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: artifacts(),
                toughness: artifacts(),
            },
        )
        .with_text("At the beginning of combat on your turn, this creature gets +1/+1 until end of turn for each artifact your opponents control."),
    )
}
