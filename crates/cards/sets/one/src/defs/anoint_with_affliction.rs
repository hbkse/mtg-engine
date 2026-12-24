use crate::ids::ANOINT_WITH_AFFLICTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Anoint with Affliction: Exile target creature if it has mana value 3 or less.
// Corrupted — Exile that creature instead if its controller has three or more poison counters.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ANOINT_WITH_AFFLICTION, "Anoint with Affliction", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::when(
            Condition::Any(vec![
                // Its mana value as it last existed (608.2h).
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().max_mana_value(3),
                },
                // "Its controller": the target's controller, not "an
                // opponent" (rule 122.1f).
                Condition::AmountAtLeast {
                    amount: Amount::poison_counters(PlayerRef::ControllerOfTarget(0)),
                    n: 3,
                },
            ]),
            Effect::exile(Objects::Target(0)),
        ),
    )
}
