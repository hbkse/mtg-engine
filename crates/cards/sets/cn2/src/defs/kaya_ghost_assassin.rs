use crate::helpers::*;
use crate::ids::KAYA_GHOST_ASSASSIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Kaya, Ghost Assassin: 0: Exile Kaya or up to one target creature. Return that card to the battlefield under its owner's control at the beginning of your next upkeep. You lose 2 life.
// −1: Each opponent loses 2 life and you gain 2 life.
// −2: Each opponent discards a card and you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        KAYA_GHOST_ASSASSIN,
        "Kaya, Ghost Assassin",
        "{2}{W}{B}",
        "Kaya",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            0,
            vec![TargetSpec::creature().optional()],
            Effect::seq(vec![
                // With a target, you choose as it resolves whether to exile Kaya
                // or that creature; Kaya only if she's still there (rule 608.2d).
                Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: Amount::TargetsChosen,
                        n: 1,
                    },
                    Effect::if_else(
                        Condition::this_on_battlefield(),
                        Effect::ChoiceOf(vec![
                            Effect::exile(Objects::This),
                            Effect::exile(Objects::Target(0)),
                        ]),
                        Effect::exile(Objects::Target(0)),
                    ),
                    Effect::when(
                        Condition::this_on_battlefield(),
                        Effect::exile(Objects::This),
                    ),
                )
                .named("exiled"),
                Effect::delayed(
                    DelayedAt::NextTime(Box::new(Trigger::your_upkeep())),
                    return_under_owners_control(Objects::named("exiled")),
                ),
                lose(2, PlayerRef::Controller),
            ]),
        )
        .with_text("0: Exile Kaya or up to one target creature. Return that card to the battlefield under its owner's control at the beginning of your next upkeep. You lose 2 life."),
    )
    .with_ability(
        Ability::loyalty(-1, vec![], drain(2)).with_text("−1: Each opponent loses 2 life and you gain 2 life."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::seq(vec![
                discard_for(1, PlayerRef::EachOpponent),
                Effect::draw(1),
            ]),
        )
        .with_text("−2: Each opponent discards a card and you draw a card."),
    )
}
