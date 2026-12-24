use crate::ids::KOZILEKS_RETURN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kozilek's Return: Devoid (This card has no color.)
// Kozilek's Return deals 2 damage to each creature.
// Whenever you cast an Eldrazi creature spell with mana value 7 or greater, you may exile this card from your graveyard. If you do, this card deals 5 damage to each creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KOZILEKS_RETURN, "Kozilek's Return", "{2}{R}")
        .devoid()
        .spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::Fixed(2),
            },
        )
        .with_ability(
            // Rule 113.6k: it works from the graveyard.
            Ability::triggered_from_graveyard(
                Trigger::casts(
                    Who::You,
                    ObjectFilter::spell()
                        .with_type(CardType::Creature)
                        .subtype("Eldrazi")
                        .min_mana_value(7),
                ),
                None,
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        // Only while it's still there (rule 400.7).
                        Effect::exile(Objects::Matching(ObjectFilter::card_in_graveyard().this()))
                            .named("exiled"),
                        Effect::when(
                            Condition::AmountAtLeast {
                                amount: Amount::named("exiled"),
                                n: 1,
                            },
                            Effect::DealDamage {
                                from: Objects::This,
                                to: DamageTo::Each(ObjectFilter::creature()),
                                amount: Amount::Fixed(5),
                            },
                        ),
                    ])),
                },
            )
            .with_text("Whenever you cast an Eldrazi creature spell with mana value 7 or greater, you may exile this card from your graveyard. If you do, this card deals 5 damage to each creature."),
        )
}
