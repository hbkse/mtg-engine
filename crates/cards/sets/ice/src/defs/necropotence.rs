use crate::ids::NECROPOTENCE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate};
use mtg_engine_core::turn::Step;

// Necropotence: Skip your draw step.
// Whenever you discard a card, exile that card from your graveyard.
// Pay 1 life: Exile the top card of your library face down. Put that card into your hand at the beginning of your next end step.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NECROPOTENCE, "Necropotence", "{B}{B}{B}")
        .with_ability(Ability::Static(StaticAbility::SkipStep {
            who: Who::You,
            step: Step::Draw,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::discards(Who::You),
                vec![],
                // "From your graveyard": a card discarded elsewhere (onto the
                // battlefield by Obstinate Baloth, or into exile by madness)
                // isn't exiled by this.
                Effect::exile(Objects::Matching(
                    ObjectFilter::card_in_graveyard().with(Predicate::Is(Objects::Triggering)),
                )),
            )
            .with_text("Whenever you discard a card, exile that card from your graveyard."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::PayLife(1)],
                vec![],
                Effect::seq(vec![
                    Effect::ExileFaceDown(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(1)),
                    }).named("exiled"),
                    // Rule 603.7c: the delayed trigger refers to the card just
                    // exiled.
                    Effect::Delayed {
                        at: DelayedAt::NextTime(Box::new(Trigger::your_end_step())),
                        effect: Box::new(Effect::ReturnToHand(Objects::named("exiled"))),
                        targets: vec![],
                        this_turn: false,
                    },
                ]),
            )
            .with_text("Pay 1 life: Exile the top card of your library face down. Put that card into your hand at the beginning of your next end step."),
        )
}
