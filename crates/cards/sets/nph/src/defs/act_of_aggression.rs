use crate::ids::ACT_OF_AGGRESSION;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Act of Aggression: ({R/P} can be paid with either {R} or 2 life.)
// Gain control of target creature an opponent controls until end of turn. Untap that creature. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ACT_OF_AGGRESSION, "Act of Aggression", "{3}{R/P}{R/P}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().opponent_controls(),
        )],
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
}
