use crate::helpers::*;
use crate::ids::BRUTAL_EXPULSION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Brutal Expulsion: Devoid (This card has no color.)
// Choose one or both —
// • Return target spell or creature to its owner's hand.
// • Brutal Expulsion deals 2 damage to target creature or planeswalker. If that creature or planeswalker would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BRUTAL_EXPULSION, "Brutal Expulsion", "{2}{U}{R}")
        .devoid()
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .any_of(vec![ObjectFilter::spell(), ObjectFilter::creature()]),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::creature().with_type(CardType::Planeswalker),
                    )],
                    Effect::seq(vec![Effect::damage(2, 0), exile_instead_of_dying(0)]),
                ),
            ],
        )
        .choosing_at_least(1)
}
