use crate::ids::CLOCKSPINNING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Clockspinning: Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Choose a counter on target permanent or suspended card. Remove that counter from that permanent or card or put another of those counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CLOCKSPINNING, "Clockspinning", "{U}")
        .with_ability(Ability::buyback("{3}"))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::in_zone(FilterZone::Any)
                    .any_of(vec![ObjectFilter::permanent(), ObjectFilter::suspended()]),
            )],
            // Rules 122.6 / 608.2d: a kind on it, then one fewer or one more.
            Effect::another_counter_of_chosen_kind(0).or_remove_it(),
        )
}
