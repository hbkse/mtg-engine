use crate::ids::TRIARCH_STALKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Triarch Stalker: Targeting Relay — At the beginning of combat on your turn, choose an opponent.
// Creatures attacking the last chosen player have menace.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRIARCH_STALKER,
        "Triarch Stalker",
        "{3}{B}{B}",
        &["Necron"],
        4,
        5,
    )
    .also_type(CardType::Artifact)
    // Rule 607.2d: a permanent has one chosen player, the last one chosen for
    // it. In a two-player game the only opponent is chosen.
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::RemembersPlayer {
                what: Objects::Matching(ObjectFilter::attached_self()),
                player: PlayerRef::EachOpponent,
            },
        )
        .with_text(
            "Targeting Relay — At the beginning of combat on your turn, choose an opponent.",
        ),
    )
    .with_ability(Ability::grant(
        ObjectFilter::creature().attacking_player(ControllerFilter::ChosenPlayer),
        Keyword::Menace,
    ))
}
