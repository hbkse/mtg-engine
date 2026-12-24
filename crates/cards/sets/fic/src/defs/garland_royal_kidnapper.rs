use crate::helpers::*;
use crate::ids::GARLAND_ROYAL_KIDNAPPER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Garland, Royal Kidnapper: When Garland enters, target opponent becomes the monarch.
// Whenever an opponent becomes the monarch, gain control of target creature that player controls for as long as they're the monarch.
// Creatures you control but don't own get +2/+2 and can't be sacrificed.
pub fn card() -> CardDefinition {
    let borrowed = || creatures_you_control().except(ObjectFilter::permanent().you_own());
    CardDefinition::creature(
        GARLAND_ROYAL_KIDNAPPER,
        "Garland, Royal Kidnapper",
        "{2}{U}{B}",
        &["Human", "Knight"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::become_monarch(PlayerRef::Target(0)),
        )
        .with_text("When Garland enters, target opponent becomes the monarch."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_monarch(Who::Opponent),
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::TriggeringPlayer),
            )],
            // Rule 611.2b: nothing if they're no longer the monarch.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::IsMonarch(PlayerRef::Triggering),
                effect: Box::new(Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("Whenever an opponent becomes the monarch, gain control of target creature that player controls for as long as they're the monarch."),
    )
    .with_ability(Ability::anthem(borrowed(), 2, 2))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: borrowed(),
        restriction: Restriction::CantBeSacrificed,
    }))
}
