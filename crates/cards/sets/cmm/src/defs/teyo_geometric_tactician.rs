use crate::helpers::*;
use crate::ids::TEYO_GEOMETRIC_TACTICIAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Teyo, Geometric Tactician: When Teyo enters, create a 0/4 white Wall creature token with defender and flying.
// +1: You and target opponent each draw a card.
// −2: Choose left or right. Until your next turn, each player may attack only the nearest opponent in the last chosen direction and planeswalkers controlled by that opponent.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        TEYO_GEOMETRIC_TACTICIAN,
        "Teyo, Geometric Tactician",
        "{2}{W}",
        "Teyo",
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("cmm", token_ids::WALL_0_4_WHITE_DEFENDER_FLYING),
            1,
        ))
        .with_text("When Teyo enters, create a 0/4 white Wall creature token with defender and flying."),
    )
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("+1: You and target opponent each draw a card."),
    )
    .with_ability(
        // Rule 102.2: with two players, each one's nearest opponent to the
        // left and to the right is the same player, so the direction changes
        // nothing: each may attack only their opponent and that opponent's
        // planeswalkers, so no battle (508.1c).
        Ability::loyalty(
            -2,
            vec![],
            Effect::UntilYourNextTurn(Box::new(Effect::restrict(
                Objects::Matching(ObjectFilter::creature()),
                Restriction::CantAttackBattles,
            ))),
        )
        .with_text("−2: Choose left or right. Until your next turn, each player may attack only the nearest opponent in the last chosen direction and planeswalkers controlled by that opponent."),
    )
}
