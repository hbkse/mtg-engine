use crate::helpers::*;
use crate::ids::JACE_THE_PERFECTED_MIND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Jace, the Perfected Mind: Compleated ({U/P} can be paid with {U} or 2 life. If life was paid, this planeswalker enters with two fewer loyalty counters.)
// +1: Until your next turn, up to one target creature gets -3/-0.
// −2: Target player mills three cards. Then if a graveyard has twenty or more cards in it, you draw three cards. Otherwise, you draw a card.
// −X: Target player mills three times X cards.
pub fn card() -> CardDefinition {
    // Rule 404.1: each player has their own graveyard.
    let a_graveyard_has_twenty = Condition::AmountAtLeast {
        amount: Amount::CountPlayers {
            players: PlayerRef::EachPlayer,
            condition: Box::new(Condition::AmountAtLeast {
                amount: count(
                    ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer),
                ),
                n: 20,
            }),
        },
        n: 1,
    };
    CardDefinition::planeswalker(
        JACE_THE_PERFECTED_MIND,
        "Jace, the Perfected Mind",
        "{2}{U}{U/P}",
        "Jace",
        5,
    )
    .legendary()
    .with_ability(Ability::compleated())
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::creature().optional()],
            Effect::UntilYourNextTurn(Box::new(Effect::pump(0, -3, 0))),
        )
        .with_text("+1: Until your next turn, up to one target creature gets -3/-0."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(3),
                },
                Effect::if_else(a_graveyard_has_twenty, Effect::draw(3), Effect::draw(1)),
            ]),
        )
        .with_text("−2: Target player mills three cards. Then if a graveyard has twenty or more cards in it, you draw three cards. Otherwise, you draw a card."),
    )
    .with_ability(
        Ability::loyalty_minus_x(
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Scaled(Box::new(Amount::X), 3),
            },
        )
        .with_text("−X: Target player mills three times X cards."),
    )
}
