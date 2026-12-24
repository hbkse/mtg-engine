use crate::ids::BECKONING_WILL_O_WISP;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Beckoning Will-o'-Wisp: Flying
// Lure the Unwary — At the beginning of combat on your turn, choose an opponent.
// Creatures attacking the last chosen player get +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BECKONING_WILL_O_WISP,
        "Beckoning Will-o'-Wisp",
        "{2}{W}",
        &["Spirit"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 607.2d: two players, so the opponent chosen is the only one.
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::RemembersPlayer {
                what: Objects::This,
                player: PlayerRef::EachOpponent,
            },
        )
        .with_text(
            "Lure the Unwary — At the beginning of combat on your turn, choose an opponent.",
        ),
    )
    .with_ability(Ability::anthem(
        ObjectFilter::creature().attacking_player(ControllerFilter::ChosenPlayer),
        1,
        0,
    ))
}
