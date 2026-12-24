use crate::helpers::*;
use crate::ids::SAURON_THE_LIDLESS_EYE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Sauron, the Lidless Eye: When Sauron enters, gain control of target creature an opponent controls until end of turn. Untap it. It gains haste until end of turn.
// {1}{B}{R}: Creatures you control get +2/+0 until end of turn. Each opponent loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAURON_THE_LIDLESS_EYE, "Sauron, the Lidless Eye", "{3}{B}{R}", &["Avatar", "Horror"], 4, 4)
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
                    Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                ]),
            )
            .with_text("When Sauron enters, gain control of target creature an opponent controls until end of turn. Untap it. It gains haste until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}{R}")],
                vec![],
                Effect::seq(vec![pump_team(2, 0), lose(2, PlayerRef::EachOpponent)]),
            )
            .with_text("{1}{B}{R}: Creatures you control get +2/+0 until end of turn. Each opponent loses 2 life."),
        )
}
