use crate::helpers::*;
use crate::ids::FAST_FORWARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Fast Forward: This spell costs {1} less to cast for each opponent you attacked this turn.
// Goad all creatures your opponents control. (Until your next turn, those creatures attack each combat if able and attack a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FAST_FORWARD, "Fast Forward", "{4}{R}")
        .with_ability(Ability::CostsLessBy(Amount::CountPlayers {
            players: PlayerRef::EachOpponent,
            condition: Box::new(Condition::happened_this_turn(
                EventFilter::new(EventKind::Attacked)
                    .object(ObjectFilter::in_zone(FilterZone::Any).you_control())
                    .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::ThatPlayer)),
            )),
        }))
        .spell(
            vec![],
            Effect::goad(Objects::Matching(opponents_creatures())),
        )
}
