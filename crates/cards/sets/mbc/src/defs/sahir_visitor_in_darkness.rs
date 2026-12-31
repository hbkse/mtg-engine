use crate::helpers::*;
use crate::ids::SAHIR_VISITOR_IN_DARKNESS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sahir, Visitor in Darkness: Eminence — At the beginning of your upkeep, Sahir deals 1 damage to you. This ability triggers only if Sahir is in the command zone or on the battlefield.
// Whenever a source you control deals exactly 1 damage to you and whenever a spell or ability you control causes you to lose exactly 1 life, put a +1/+1 counter on Sahir. If this is the second time this ability has resolved this turn, draw a card.
pub fn card() -> CardDefinition {
    let mut burn = Ability::eminence(
        Trigger::your_upkeep(),
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Players(PlayerRef::Controller),
            amount: Amount::Fixed(1),
        },
    );
    // "Triggers only if" isn't an intervening "if" (rule 603.4): where it is
    // matters only as it triggers.
    if let Ability::Triggered(t) = &mut burn {
        t.condition = None;
    }
    CardDefinition::creature(
        SAHIR_VISITOR_IN_DARKNESS,
        "Sahir, Visitor in Darkness",
        "{1}{B}{B}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        burn
        .with_text("Eminence — At the beginning of your upkeep, Sahir deals 1 damage to you. This ability triggers only if Sahir is in the command zone or on the battlefield."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::On(
                    EventFilter::new(EventKind::SourceDealtDamage)
                        .source(ObjectFilter::in_zone(FilterZone::Any).you_control())
                        .with(EventPredicate::DealtExactly {
                            amount: 1,
                            player: Some(Who::You),
                        }),
                ),
                Trigger::On(
                    EventFilter::life_lost(Who::You)
                        .with(EventPredicate::CauseControlledBy(Who::You))
                        .with(EventPredicate::AmountAtLeast(1))
                        .with(EventPredicate::AmountAtMost(1)),
                ),
            ]),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::ThisAbilityResolutionsThisTurn,
                        n: 2,
                    },
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("Whenever a source you control deals exactly 1 damage to you and whenever a spell or ability you control causes you to lose exactly 1 life, put a +1/+1 counter on Sahir. If this is the second time this ability has resolved this turn, draw a card."),
    )
}
