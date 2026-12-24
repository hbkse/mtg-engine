use crate::helpers::*;
use crate::ids::CRYPTOLITH_FRAGMENT_AURORA_OF_EMRAKUL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Cryptolith Fragment: This artifact enters tapped.
// {T}: Add one mana of any color. Each player loses 1 life.
// At the beginning of your upkeep, if each player has 10 or less life, transform this artifact.
// // Aurora of Emrakul: Flying, deathtouch
// Whenever this creature attacks, each opponent loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        CRYPTOLITH_FRAGMENT_AURORA_OF_EMRAKUL,
        "Cryptolith Fragment",
        "{3}",
    )
    .with_ability(Ability::enters_tapped())
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::seq(vec![
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
            lose(1, PlayerRef::EachPlayer),
        ]),
    ))
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            // "Each player has 10 or less life": no player has 11 or more.
            Condition::Not(Box::new(Condition::ForAnyPlayer {
                players: PlayerRef::EachPlayer,
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::LifeOf(PlayerRef::ThatPlayer),
                    n: 11,
                }),
            })),
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("At the beginning of your upkeep, if each player has 10 or less life, transform this artifact."),
    )
    .with_back_face(
        CardDefinition::creature(
            CRYPTOLITH_FRAGMENT_AURORA_OF_EMRAKUL,
            "Aurora of Emrakul",
            "",
            &["Eldrazi", "Reflection"],
            1,
            4,
        )
        .with_keywords(&[Keyword::Flying, Keyword::Deathtouch])
        .with_ability(
            Ability::when_attacks(lose(3, PlayerRef::EachOpponent))
                .with_text("Whenever this creature attacks, each opponent loses 3 life."),
        ),
    )
}
