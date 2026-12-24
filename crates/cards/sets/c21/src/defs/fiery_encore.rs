use crate::helpers::*;
use crate::ids::FIERY_ENCORE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};
// Fiery Encore: Discard a card, then draw a card. When you discard a nonland card this way, Fiery Encore deals damage equal to that card's mana value to target creature or planeswalker.
// Storm (When you cast this spell, copy it for each spell cast before it this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FIERY_ENCORE, "Fiery Encore", "{4}{R}")
        .spell(
            vec![],
            Effect::seq(vec![
                discard(1).named("discarded"),
                Effect::SetX(Amount::Aggregate {
                    over: Objects::named("discarded"),
                    what: Aggregate::TotalManaValue,
                }),
                // Rule 603.12: "When you discard a nonland card this way",
                // wherever the card went (exile, by madness, 702.35a).
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("discarded"),
                        filter: ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(creature_or_planeswalker())],
                        effect: Box::new(Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Target(0),
                            amount: Amount::X,
                        }),
                    },
                ),
                Effect::draw(1),
            ]),
        )
        .with_ability(Ability::storm())
}
