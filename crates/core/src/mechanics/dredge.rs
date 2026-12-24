//! Dredge (keyword ability 702.52).
//!
//! Rule 702.52a: dredge is a static ability that functions only while the
//! card is in a graveyard. "Dredge N" means "As long as you have at least N
//! cards in your library, if you would draw a card, you may instead mill N
//! cards and return this card from your graveyard to your hand." 702.52b:
//! a player with fewer cards in their library than N can't use it.
//!
//! How it's built: a composition. `Ability::dredge(n)` is a static ability
//! under "this card is in your graveyard" (113.6b: so it functions there)
//! that replaces each single draw (614.11, `ProposedEvent::Draw` with
//! the library condition) with `Instead::Optional`: as the draw is
//! replaced, its controller chooses between milling N and returning the
//! card, and drawing (the existing optional-replacement choice). Declining
//! leaves the draw to the other replacements, so with several dredge cards
//! the player picks which, if any, replaces it (616.1).

use crate::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use crate::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use crate::target::ObjectFilter;

impl Ability {
    /// Dredge N (rule 702.52a).
    pub fn dredge(n: u32) -> Ability {
        let library = Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::card_in_library().you_own()),
            what: Aggregate::Count,
        };
        Ability::as_long_as(
            Condition::this_card_in_your_graveyard(),
            StaticAbility::Replace {
                event: ProposedEvent::Draw {
                    who: Who::You,
                    // Rule 702.52b.
                    condition: Some(Condition::AmountAtLeast {
                        amount: library,
                        n: n as i32,
                    }),
                    already_drawn: 0,
                },
                instead: Instead::Optional(Box::new(Instead::Effect(Box::new(Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(n as i32),
                    },
                    Effect::ReturnToHand(Objects::This),
                ]))))),
            },
        )
    }
}
