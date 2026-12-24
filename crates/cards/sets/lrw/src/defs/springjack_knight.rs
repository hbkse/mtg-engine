use crate::ids::SPRINGJACK_KNIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Springjack Knight: Whenever this creature attacks, clash with an opponent. If you win, target creature gains double strike until end of turn. (Each clashing player reveals the top card of their library, then puts that card on their choice of the top or bottom. A player wins if their card had a greater mana value.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPRINGJACK_KNIGHT,
        "Springjack Knight",
        "{2}{W}",
        &["Kithkin", "Knight"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::clash(),
                Effect::when(
                    Condition::won_clash(),
                    Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
                ),
            ]),
        )
        .with_text("Whenever this creature attacks, clash with an opponent. If you win, target creature gains double strike until end of turn."),
    )
}
