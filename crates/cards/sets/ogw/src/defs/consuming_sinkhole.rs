use crate::ids::CONSUMING_SINKHOLE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Consuming Sinkhole: Devoid (This card has no color.)
// Choose one —
// • Exile target land creature.
// • Consuming Sinkhole deals 4 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONSUMING_SINKHOLE, "Consuming Sinkhole", "{3}{R}")
        .devoid()
        .modal(vec![
            (
                vec![TargetSpec::object(
                    ObjectFilter::creature().with(Predicate::Type(vec![CardType::Land])),
                )],
                Effect::exile(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::player_or_planeswalker()],
                Effect::damage(4, 0),
            ),
        ])
}
