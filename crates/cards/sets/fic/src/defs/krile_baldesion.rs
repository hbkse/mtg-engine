use crate::helpers::*;
use crate::ids::KRILE_BALDESION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Krile Baldesion: Lifelink
// Trace Aether — Whenever you cast a noncreature spell, you may return target creature card with mana value equal to that spell's mana value from your graveyard to your hand. Do this only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KRILE_BALDESION, "Krile Baldesion", "{W}{U}", &["Dwarf", "Wizard"], 2, 1)
        .legendary()
        .with_keywords(&[Keyword::Lifelink])
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(noncreature_spell()),
                vec![TargetSpec::object(
                    creature_card_in_your_graveyard().mana_value_amount(Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::ManaValue,
                    }),
                )],
                // Rule 603.2h: used up for the turn only if it's done.
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::DoneOnceThisTurn,
                        Effect::ReturnToHand(Objects::Target(0)),
                    ])),
                },
            )
            .do_only_once_each_turn()
            .with_text("Trace Aether — Whenever you cast a noncreature spell, you may return target creature card with mana value equal to that spell's mana value from your graveyard to your hand. Do this only once each turn."),
        )
}
