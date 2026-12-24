use crate::helpers::*;
use crate::ids::O_KAGACHI_VENGEFUL_KAMI;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::TargetSpec;

// O-Kagachi, Vengeful Kami: Flying, trample
// Whenever O-Kagachi deals combat damage to a player, if that player attacked you during their last turn, exile target nonland permanent that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        O_KAGACHI_VENGEFUL_KAMI,
        "O-Kagachi, Vengeful Kami",
        "{1}{W}{U}{B}{R}{G}",
        &["Dragon", "Spirit"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_deals_combat_damage_to_player(),
            // Rule 508.1b: a creature declared attacking you, not only a
            // planeswalker of yours.
            Condition::ForAnyPlayer {
                players: PlayerRef::Triggering,
                condition: Box::new(Condition::Happened {
                    event: EventFilter::new(EventKind::Attacked)
                        .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer))
                        .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::Controller)),
                    window: Window::ThatPlayersLastTurn,
                }),
            },
            vec![TargetSpec::object(
                nonland_permanent().triggering_player_controls(),
            )],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("Whenever O-Kagachi deals combat damage to a player, if that player attacked you during their last turn, exile target nonland permanent that player controls."),
    )
}
