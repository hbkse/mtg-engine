use crate::ids::PROHIBIT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Prohibit: Kicker {2} (You may pay an additional {2} as you cast this spell.)
// Counter target spell if its mana value is 2 or less. If this spell was kicked, counter that spell if its mana value is 4 or less instead.
pub fn card() -> CardDefinition {
    // Any spell is a legal target; its mana value is checked on resolution.
    let at_most = |mv| Condition::Matches {
        what: Objects::Target(0),
        filter: ObjectFilter::in_zone(FilterZone::Any).max_mana_value(mv),
    };
    CardDefinition::instant(PROHIBIT, "Prohibit", "{1}{U}")
        .with_ability(Ability::kicker("{2}"))
        .spell(
            vec![TargetSpec::spell()],
            Effect::when(
                Condition::Any(vec![
                    at_most(2),
                    Condition::All(vec![Condition::Kicked, at_most(4)]),
                ]),
                Effect::counter(0),
            ),
        )
}
