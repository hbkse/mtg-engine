use crate::ids::PORTENT_TRACKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Portent Tracker: {T}: Untap target land.
// {T}: Choose target battle. If an opponent protects it, remove a defense counter from it. Otherwise, put a defense counter on it. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PORTENT_TRACKER, "Portent Tracker", "{1}{G}", &["Satyr", "Scout"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Land),
                )],
                Effect::Untap(Objects::Target(0)),
            )
            .with_text("{T}: Untap target land."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Battle),
                )],
                // Rule 310.9e: "if an opponent protects it", as it resolves.
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent().protected_by(ControllerFilter::Opponent),
                    },
                    Effect::RemoveCounters {
                        from: Objects::Target(0),
                        counter: CounterKind::defense(),
                        count: Amount::Fixed(1),
                    },
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::defense(),
                        count: Amount::Fixed(1),
                    },
                ),
            )
            .with_text("{T}: Choose target battle. If an opponent protects it, remove a defense counter from it. Otherwise, put a defense counter on it. Activate only as a sorcery."),
        )
}
