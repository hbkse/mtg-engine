use crate::ids::NINE_LIVES;
use mtg_engine_core::ability::{
    Ability, Keyword::*, PreventionAmount, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Nine Lives: Hexproof
// If a source would deal damage to you, prevent that damage and put an incarnation counter on this enchantment.
// When there are nine or more incarnation counters on this enchantment, exile it.
// When this enchantment leaves the battlefield, you lose the game.
pub fn card() -> CardDefinition {
    let incarnation = || CounterKind::Named("incarnation".into());
    CardDefinition::enchantment(NINE_LIVES, "Nine Lives", "{1}{W}{W}")
        .with_keywords(&[Hexproof])
        // Rules 615.1a / 615.5.
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: None,
            to_player: Some(Who::You),
            // "If a source would deal damage": each source's (rule 510.2).
            from: Some(ObjectFilter::in_zone(FilterZone::Any)),
            amount: PreventionAmount::All,
            then: Some(Box::new(Effect::PutCounters {
                on: Objects::This,
                counter: incarnation(),
                count: Amount::Fixed(1),
            })),
        }))
        // Rule 603.8: a state trigger.
        .with_ability(
            Ability::triggered(
                Trigger::State(Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(incarnation()),
                    },
                    n: 9,
                }),
                vec![],
                Effect::exile(Objects::This),
            )
            .with_text(
                "When there are nine or more incarnation counters on this enchantment, exile it.",
            ),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::LoseGame {
                    player: PlayerRef::Controller,
                },
            )
            .with_text("When this enchantment leaves the battlefield, you lose the game."),
        )
}
