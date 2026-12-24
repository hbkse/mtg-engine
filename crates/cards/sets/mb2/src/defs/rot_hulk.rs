use crate::ids::ROT_HULK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rot Hulk: Menace
// When this creature enters, return up to X target Zombie cards from your graveyard to the battlefield, where X is the number of opponents you have.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROT_HULK, "Rot Hulk", "{5}{B}{B}", &["Zombie"], 5, 5)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![
                    TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .you_control()
                            .subtype("Zombie"),
                    )
                    .up_to(Amount::CountPlayers {
                        players: PlayerRef::EachOpponent,
                        condition: Box::new(Condition::All(vec![])),
                    }),
                ],
                Effect::put_onto_battlefield(Objects::EachTarget),
            )
            .with_text("When this creature enters, return up to X target Zombie cards from your graveyard to the battlefield, where X is the number of opponents you have."),
        )
}
