use crate::ids::DOVINS_ACUITY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Dovin's Acuity: When this enchantment enters, you gain 2 life and draw a card.
// Whenever you cast an instant spell during your main phase, you may return this enchantment to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DOVINS_ACUITY, "Dovin's Acuity", "{1}{W}{U}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![Effect::gain_life(2), Effect::draw(1)]))
                .with_text("When this enchantment enters, you gain 2 life and draw a card."),
        )
        .with_ability(
            Ability::triggered(
                // Rule 603.2: part of the trigger event, not an intervening if.
                Trigger::While {
                    trigger: Box::new(Trigger::casts(
                        Who::You,
                        ObjectFilter::spell().with_type(CardType::Instant),
                    )),
                    condition: Condition::All(vec![
                        Condition::YourTurn,
                        Condition::Any(vec![
                            Condition::DuringStep(Step::PrecombatMain),
                            Condition::DuringStep(Step::PostcombatMain),
                        ]),
                    ]),
                },
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::ReturnToHand(Objects::Matching(
                        ObjectFilter::attached_self(),
                    ))),
                },
            )
            .with_text("Whenever you cast an instant spell during your main phase, you may return this enchantment to its owner's hand."),
        )
}
