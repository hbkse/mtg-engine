use crate::ids::MOGG_ASSASSIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mogg Assassin: {T}: You choose target creature an opponent controls, and that opponent chooses target creature. Flip a coin. If you win the flip, destroy the creature you chose. If you lose the flip, destroy the creature your opponent chose.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOGG_ASSASSIN,
        "Mogg Assassin",
        "{2}{R}",
        &["Goblin", "Assassin"],
        2,
        1,
    )
    // Rule 601.2c: the targets are chosen in the order written.
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![
                TargetSpec::object(ObjectFilter::creature().opponent_controls()),
                TargetSpec::creature().of_an_opponents_choice(),
            ],
            Effect::flip_coin(
                Some(Effect::Destroy(Objects::Target(0))),
                Some(Effect::Destroy(Objects::Target(1))),
            ),
        )
        .with_text("{T}: You choose target creature an opponent controls, and that opponent chooses target creature. Flip a coin. If you win the flip, destroy the creature you chose. If you lose the flip, destroy the creature your opponent chose."),
    )
}
