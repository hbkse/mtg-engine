use crate::ids::HIDEOUS_TASKMASTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Hideous Taskmaster: Devoid (This card has no color.)
// When you cast this spell, for each opponent, gain control of up to one target creature that player controls until end of turn. Untap those creatures. They gain trample, haste, and annihilator 1 until end of turn.
// Trample, haste, annihilator 1 (Whenever this creature attacks, defending player sacrifices a permanent of their choice.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIDEOUS_TASKMASTER,
        "Hideous Taskmaster",
        "{6}{R}",
        &["Eldrazi"],
        7,
        2,
    )
    .devoid()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![TargetSpec::creature().opponent_controls().up_to(Amount::Fixed(1))],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::Untap(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                Effect::gain_ability(Objects::Target(0), Ability::annihilator(1)),
            ]),
        )
        .with_text("When you cast this spell, for each opponent, gain control of up to one target creature that player controls until end of turn. Untap those creatures. They gain trample, haste, and annihilator 1 until end of turn."),
    )
    .with_keywords(&[Keyword::Trample, Keyword::Haste])
    .with_ability(Ability::annihilator(1))
}
