use crate::helpers::*;
use crate::ids::DEADLY_EMBRACE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deadly Embrace: Destroy target creature an opponent controls. Then draw a card for each creature that died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEADLY_EMBRACE, "Deadly Embrace", "{3}{B}{B}").spell(
        vec![TargetSpec::object(opponents_creature())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::count_this_turn(EventFilter::dies(ObjectFilter::creature())),
            },
        ]),
    )
}
