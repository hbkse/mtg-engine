use crate::helpers::*;
use crate::ids::CRYPTIC_COAT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cryptic Coat: When this Equipment enters, cloak the top card of your library, then attach this Equipment to it. (To cloak a card, put it onto the battlefield face down as a 2/2 creature with ward {2}. Turn it face up any time for its mana cost if it's a creature card.)
// Equipped creature gets +1/+0 and can't be blocked.
// {1}{U}: Return this Equipment to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CRYPTIC_COAT, "Cryptic Coat", "{2}{U}")
        .with_subtypes(&["Equipment"])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::cloak_top(1).named("manifested"),
                // Rule 701.3a: "attach it to" the cloaked permanent.
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::named("manifested"),
                },
            ]))
            .with_text("When this Equipment enters, cloak the top card of your library, then attach this Equipment to it."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBeBlocked,
        }))
        .with_ability(
            Ability::activated(vec![mana("{1}{U}")], vec![], Effect::ReturnToHand(Objects::This))
                .with_text("{1}{U}: Return this Equipment to its owner's hand."),
        )
}
