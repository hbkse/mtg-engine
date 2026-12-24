use crate::helpers::*;
use crate::ids::OVERCLOCKED_ELECTROMANCER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Overclocked Electromancer: At the beginning of combat on your turn, you may pay {E}{E}{E}. If you do, put a +1/+1 counter on this creature.
// Whenever this creature attacks, double its power until end of turn.
// Whenever this creature deals combat damage to a creature, if that creature was dealt excess damage this turn, you get X {E}, where X is that excess damage.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OVERCLOCKED_ELECTROMANCER,
        "Overclocked Electromancer",
        "{2}{R}",
        &["Lizard", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Energy {
                    amount: Amount::Fixed(3),
                },
                then: Some(Box::new(plus_one_counter(Objects::This))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of combat on your turn, you may pay {E}{E}{E}. If you do, put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::double_power(Objects::This),
        )
        .with_text("Whenever this creature attacks, double its power until end of turn."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Creature,
            ),
            // Rule 120.10: excess damage this turn, from all sources.
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::creature().excess_damage_this_turn(),
            },
            vec![],
            Effect::energy(
                PlayerRef::Controller,
                Amount::SumExcessDamage {
                    event: EventFilter::new(EventKind::DamageDealt)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .with_type(CardType::Creature)
                                .among(Objects::Triggering),
                        )
                        .with(EventPredicate::Excess),
                    window: Window::ThisTurn,
                },
            ),
        )
        .with_text("Whenever this creature deals combat damage to a creature, if that creature was dealt excess damage this turn, you get X {E}, where X is that excess damage."),
    )
}
