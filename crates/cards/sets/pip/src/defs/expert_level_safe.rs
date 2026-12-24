use crate::helpers::*;
use crate::ids::EXPERT_LEVEL_SAFE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::TargetSpec;

// Expert-Level Safe: When this artifact enters, exile the top two cards of your library face down.
// {1}, {T}: You and target opponent each secretly choose 1, 2, or 3. Then those choices are revealed. If they match, sacrifice this artifact and put all cards exiled with it into their owners' hands. Otherwise, exile the top card of your library face down.
pub fn card() -> CardDefinition {
    let exile_top = |n| {
        Effect::ExileFaceDownWithSource(Objects::TopOfLibrary {
            of: PlayerRef::Controller,
            count: Box::new(Amount::Fixed(n)),
        })
    };
    // Each player's number, once both are revealed.
    let chosen_by = |player| Amount::GreatestForPlayers {
        players: player,
        amount: Box::new(Amount::ChosenNumber),
    };
    CardDefinition::artifact(EXPERT_LEVEL_SAFE, "Expert-Level Safe", "{2}")
.with_ability(Ability::when_enters(exile_top(2)).with_text("When this artifact enters, exile the top two cards of your library face down."))
.with_ability(
    Ability::activated(
        vec![mana("{1}"), Cost::Tap],
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::SecretlyChooseNumbers {
                players: PlayerRef::EachPlayer,
                min: 1,
                max: Some(Amount::Fixed(3)),
                not_chosen_before: false,
                guess: None,
                asked: 0,
            },
            Effect::if_else(
                Condition::AmountEquals {
                    amount: Amount::Minus(
                        Box::new(chosen_by(PlayerRef::Controller)),
                        Box::new(chosen_by(PlayerRef::Target(0))),
                    ),
                    n: 0,
                },
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    Effect::ReturnToHand(Objects::ExiledWithThis),
                ]),
                exile_top(1),
            ),
        ]),
    )
    .with_text("{1}, {T}: You and target opponent each secretly choose 1, 2, or 3. Then those choices are revealed. If they match, sacrifice this artifact and put all cards exiled with it into their owners' hands. Otherwise, exile the top card of your library face down."),
)
}
