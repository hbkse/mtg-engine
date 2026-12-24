use crate::helpers::*;
use crate::ids::WHIRLWIND_KILLER_CYCLONE;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ControllerFilter, TargetSpec};

// Whirlwind, Killer Cyclone: Haste
// Whenever one or more creatures you control that entered this turn attack a player, target creature that player controls can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHIRLWIND_KILLER_CYCLONE,
        "Whirlwind, Killer Cyclone",
        "{2}{R}",
        &["Mutant", "Villain"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Attacked).object(
                    creatures_you_control()
                        .entered_zone_this_turn()
                        .attacking_player(ControllerFilter::Any),
                ),
            ),
            // Two players: "that player", the one attacked, is the opponent.
            vec![TargetSpec::creature().opponent_controls()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("Whenever one or more creatures you control that entered this turn attack a player, target creature that player controls can't block this turn."),
    )
}
