use crate::helpers::*;
use crate::ids::VERITY_CIRCLE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Verity Circle: Whenever a creature an opponent controls becomes tapped, if it isn't being declared as an attacker, you may draw a card.
// {4}{U}: Tap target creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VERITY_CIRCLE, "Verity Circle", "{2}{U}")
        .with_ability(
            Ability::triggered(
                // Rule 508.1f: not as it's declared an attacker.
                Trigger::On(
                    EventFilter::new(EventKind::Tapped)
                        .object(ObjectFilter::creature().opponent_controls())
                        .without(EventPredicate::TappedAttacking),
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::draw(1)),
                },
            )
            .with_text("Whenever a creature an opponent controls becomes tapped, if it isn't being declared as an attacker, you may draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(cost("{4}{U}"))],
                vec![TargetSpec::object(
                    ObjectFilter::creature().without_keyword(Keyword::Flying),
                )],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("{4}{U}: Tap target creature without flying."),
        )
}
