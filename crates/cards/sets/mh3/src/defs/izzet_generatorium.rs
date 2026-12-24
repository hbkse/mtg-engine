use crate::ids::IZZET_GENERATORIUM;
use mtg_engine_core::ability::{
    Ability, ActivatedAbility, Cost, Instead, ProposedEvent, StaticAbility, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::object::CounterKind;

// Izzet Generatorium: If you would get one or more {E} (energy counters), you get that many plus one {E} instead.
// {T}: Draw a card. Activate only if you've paid or lost four or more {E} this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(IZZET_GENERATORIUM, "Izzet Generatorium", "{U}{R}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::counters_put_on_players(
                Some(CounterKind::energy()),
                Who::Any,
                Who::You,
            ),
            instead: Instead::plus(1),
        }))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::AmountAtLeast {
                    amount: Amount::your_counters_lost_this_turn(CounterKind::energy()),
                    n: 4,
                }),
                ..ActivatedAbility::new(vec![Cost::Tap], vec![], Effect::draw(1))
            })
            .with_text("{T}: Draw a card. Activate only if you've paid or lost four or more {E} this turn."),
        )
}
