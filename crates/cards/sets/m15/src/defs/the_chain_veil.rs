use crate::helpers::*;
use crate::ids::THE_CHAIN_VEIL;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// The Chain Veil: At the beginning of your end step, if you didn't activate a loyalty ability of a planeswalker this turn, you lose 2 life.
// {4}, {T}: For each planeswalker you control, you may activate one of its loyalty abilities once this turn as though none of its loyalty abilities have been activated this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_CHAIN_VEIL, "The Chain Veil", "{4}")
        .legendary()
        .with_ability(
            // Rules 603.4 / 606.3.
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::Not(Box::new(Condition::Happened {
                    event: EventFilter::new(EventKind::AbilityActivated)
                        .by(Who::You)
                        .with(EventPredicate::LoyaltyAbility)
                        .with(EventPredicate::Source(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .with_type(CardType::Planeswalker),
                        )),
                    window: Window::ThisTurn,
                })),
                vec![],
                lose(2, PlayerRef::Controller),
            )
            .with_text("At the beginning of your end step, if you didn't activate a loyalty ability of a planeswalker this turn, you lose 2 life."),
        )
        .with_ability(
            // Rule 606.3's exception, one more each time it resolves; rule
            // 611.2c: it covers the planeswalkers that come under your
            // control later this turn too (the card's rulings).
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![],
                Effect::grant_player_abilities(vec![Ability::Static(
                    StaticAbility::AdditionalLoyaltyActivation {
                        filter: planeswalker().you_control(),
                    },
                )]),
            )
            .with_text("{4}, {T}: For each planeswalker you control, you may activate one of its loyalty abilities once this turn as though none of its loyalty abilities have been activated this turn."),
        )
}
