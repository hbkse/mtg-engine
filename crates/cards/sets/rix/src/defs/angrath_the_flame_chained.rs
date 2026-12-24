use crate::helpers::*;
use crate::ids::ANGRATH_THE_FLAME_CHAINED;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Angrath, the Flame-Chained: +1: Each opponent discards a card and loses 2 life.
// −3: Gain control of target creature until end of turn. Untap it. It gains haste until end of turn. Sacrifice it at the beginning of the next end step if it has mana value 3 or less.
// −8: Each opponent loses life equal to the number of cards in their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        ANGRATH_THE_FLAME_CHAINED,
        "Angrath, the Flame-Chained",
        "{3}{B}{R}",
        "Angrath",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::EachOpponent,
                    count: Some(Amount::Fixed(1)),
                },
                lose(2, PlayerRef::EachOpponent),
            ]),
        )
        .with_text("+1: Each opponent discards a card and loses 2 life."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::Untap(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                // Rule 603.7c: "it" is the target; the mana value is checked
                // as the delayed trigger resolves.
                at_next_end_step(Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent().max_mana_value(3),
                    },
                    Effect::sacrifice(Objects::Target(0)),
                )),
            ]),
        )
        .with_text("−3: Gain control of target creature until end of turn. Untap it. It gains haste until end of turn. Sacrifice it at the beginning of the next end step if it has mana value 3 or less."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: count(ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent)),
            },
        )
        .with_text("−8: Each opponent loses life equal to the number of cards in their graveyard."),
    )
}
