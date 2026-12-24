use crate::ids::UNBOUND_FLOURISHING;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Unbound Flourishing: Whenever you cast a permanent spell with a mana cost that contains {X}, double the value of X.
// Whenever you cast an instant or sorcery spell or activate an ability, if that spell's mana cost or that ability's activation cost contains {X}, copy that spell or ability. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    let instant_or_sorcery =
        || ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]);
    CardDefinition::enchantment(UNBOUND_FLOURISHING, "Unbound Flourishing", "{2}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::You,
                    ObjectFilter::spell()
                        .any_type(&CardType::PERMANENT_TYPES)
                        .x_in_mana_cost(),
                ),
                vec![],
                Effect::DoubleX(Objects::Triggering),
            )
            .with_text("Whenever you cast a permanent spell with a mana cost that contains {X}, double the value of X."),
        )
        .with_ability(
            Ability::triggered(
                // What the costs contain can't change once it's cast or
                // activated, so nothing is left to check as it resolves
                // (603.4).
                Trigger::AnyOf(vec![
                    Trigger::casts(Who::You, instant_or_sorcery().x_in_mana_cost()),
                    Trigger::On(
                        EventFilter::new(EventKind::AbilityActivated)
                            .by(Who::You)
                            .with(EventPredicate::XInCost),
                    ),
                ]),
                vec![],
                // What an activation is about is its source, never a spell.
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::Triggering,
                        filter: instant_or_sorcery(),
                    },
                    Effect::copy_spells(Objects::Triggering),
                    Effect::CopyAbility {
                        target: Objects::TriggeringOther,
                    },
                ),
            )
            .with_text("Whenever you cast an instant or sorcery spell or activate an ability, if that spell's mana cost or that ability's activation cost contains {X}, copy that spell or ability. You may choose new targets for the copy."),
        )
}
