use crate::helpers::*;
use crate::ids::ZIDANE_TANTALUS_THIEF;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::{Haste, Lifelink};
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::TargetSpec;

// Zidane, Tantalus Thief: When Zidane enters, gain control of target creature an opponent controls until end of turn. Untap it. It gains lifelink and haste until end of turn.
// Whenever an opponent gains control of a permanent from you, you create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZIDANE_TANTALUS_THIEF,
        "Zidane, Tantalus Thief",
        "{3}{R}{W}",
        &["Human", "Mutant", "Scout"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::Untap(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Lifelink),
                Effect::gain_keyword(Objects::Target(0), Haste),
            ]),
        )
        .with_text("When Zidane enters, gain control of target creature an opponent controls until end of turn. Untap it. It gains lifelink and haste until end of turn."),
    )
    // Rule 613.1b.
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::gains_control(Who::Opponent, Who::You)),
            vec![],
            Effect::create_tokens(token("fin", token_ids::TREASURE), 1),
        )
        .with_text("Whenever an opponent gains control of a permanent from you, you create a Treasure token."),
    )
}
