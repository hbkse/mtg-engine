use crate::ids::OGRE_GEARGRABBER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Ogre Geargrabber: Whenever this creature attacks, gain control of target Equipment an opponent controls until end of turn. Attach it to this creature. When you lose control of that Equipment, unattach it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OGRE_GEARGRABBER,
        "Ogre Geargrabber",
        "{4}{R}{R}",
        &["Ogre", "Warrior"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Equipment")
                    .opponent_controls(),
            )],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::Attach {
                    what: Objects::Target(0),
                    to: Objects::This,
                },
                // Rule 603.10d: a delayed trigger that looks back.
                Effect::Delayed {
                    at: DelayedAt::LoseControl { target: 0 },
                    effect: Box::new(Effect::Unattach(Objects::Target(0))),
                    targets: vec![],
                    this_turn: false,
                },
            ]),
        )
        .with_text("Whenever this creature attacks, gain control of target Equipment an opponent controls until end of turn. Attach it to this creature. When you lose control of that Equipment, unattach it."),
    )
}
