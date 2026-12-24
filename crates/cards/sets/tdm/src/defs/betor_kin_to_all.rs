use crate::helpers::*;
use crate::ids::BETOR_KIN_TO_ALL;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};

// Betor, Kin to All: Flying
// At the beginning of your end step, if creatures you control have total toughness 10 or greater, draw a card. Then if creatures you control have total toughness 20 or greater, untap each creature you control. Then if creatures you control have total toughness 40 or greater, each opponent loses half their life, rounded up.
pub fn card() -> CardDefinition {
    let toughness_at_least = |n: i32| Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::Matching(creatures_you_control()),
            what: Aggregate::TotalToughness,
        },
        n,
    };
    CardDefinition::creature(
        BETOR_KIN_TO_ALL,
        "Betor, Kin to All",
        "{2}{W}{B}{G}",
        &["Spirit", "Dragon"],
        5,
        7,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered_if(
            mtg_engine_core::ability::Trigger::your_end_step(),
            toughness_at_least(10),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::when(
                    toughness_at_least(20),
                    Effect::Untap(Objects::Matching(creatures_you_control())),
                ),
                Effect::when(
                    toughness_at_least(40),
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachOpponent,
                        effect: Box::new(Effect::LoseLife {
                            player: PlayerRef::ThatPlayer,
                            amount: Amount::Half {
                                of: Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                                round_up: true,
                            },
                        }),
                    },
                ),
            ]),
        )
        .with_text("At the beginning of your end step, if creatures you control have total toughness 10 or greater, draw a card. Then if creatures you control have total toughness 20 or greater, untap each creature you control. Then if creatures you control have total toughness 40 or greater, each opponent loses half their life, rounded up."),
    )
}
