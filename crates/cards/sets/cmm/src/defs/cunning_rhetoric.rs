use crate::helpers::*;
use crate::ids::CUNNING_RHETORIC;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};

// Cunning Rhetoric: Whenever an opponent attacks you and/or one or more planeswalkers you control, exile the top card of that player's library. You may play that card for as long as it remains exiled, and you may spend mana as though it were mana of any color to cast it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CUNNING_RHETORIC, "Cunning Rhetoric", "{2}{B}").with_ability(
        Ability::triggered(
            // Rule 508.1b: once for the whole declaration of attackers.
            Trigger::On(
                EventFilter::attacked(Who::Opponent)
                    .with(EventPredicate::AttackedPlayerOrTheirPlaneswalker(Who::You)),
            ),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    // Rule 508.1: only the active player attacks.
                    of: PlayerRef::ActivePlayer,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms {
                        any_color: true,
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("Whenever an opponent attacks you and/or one or more planeswalkers you control, exile the top card of that player's library. You may play that card for as long as it remains exiled, and you may spend mana as though it were mana of any color to cast it."),
    )
}
