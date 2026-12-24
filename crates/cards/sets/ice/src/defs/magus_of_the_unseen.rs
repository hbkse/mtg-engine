use crate::helpers::*;
use crate::ids::MAGUS_OF_THE_UNSEEN;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Magus of the Unseen: {1}{U}, {T}: Untap target artifact an opponent controls and gain control of it until end of turn. It gains haste until end of turn. When you lose control of the artifact, tap it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGUS_OF_THE_UNSEEN,
        "Magus of the Unseen",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .opponent_controls(),
            )],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                // Rule 603.10d: a delayed trigger that looks back.
                Effect::Delayed {
                    at: DelayedAt::LoseControl { target: 0 },
                    effect: Box::new(Effect::Tap(Objects::Target(0))),
                    targets: vec![],
                    this_turn: false,
                },
            ]),
        )
        .with_text("{1}{U}, {T}: Untap target artifact an opponent controls and gain control of it until end of turn. It gains haste until end of turn. When you lose control of the artifact, tap it."),
    )
}
