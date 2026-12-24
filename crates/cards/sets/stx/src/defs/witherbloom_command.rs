use crate::ids::WITHERBLOOM_COMMAND;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Witherbloom Command: Choose two —
// • Target player mills three cards, then you return a land card from your graveyard to your hand.
// • Destroy target noncreature, nonland permanent with mana value 2 or less.
// • Target creature gets -3/-1 until end of turn.
// • Target opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WITHERBLOOM_COMMAND, "Witherbloom Command", "{B}{G}").modal_choose(
        2,
        false,
        vec![
            (
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(3),
                    },
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Land)
                            .you_control(),
                        1,
                    )
                    .named("chosen"),
                    Effect::ReturnToHand(Objects::named("chosen")),
                ]),
            ),
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .not_type(CardType::Creature)
                        .not_type(CardType::Land)
                        .max_mana_value(2),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
            (vec![TargetSpec::creature()], Effect::pump(0, -3, -1)),
            (
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::LoseLife {
                        player: PlayerRef::Target(0),
                        amount: Amount::Fixed(2),
                    },
                    Effect::gain_life(2),
                ]),
            ),
        ],
    )
}
