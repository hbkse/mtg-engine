use crate::ids::POWERBALANCE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Powerbalance: Whenever an opponent casts a spell, you may reveal the top card of your library. If you do, you may cast that card without paying its mana cost if the two spells have the same mana value.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::enchantment(POWERBALANCE, "Powerbalance", "{R}{R}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            vec![],
            Effect::when(
                // A card to reveal.
                Condition::Matches {
                    what: top(),
                    filter: ObjectFilter::card_in_library(),
                },
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::Reveal(top()),
                        // "The two spells": the one that triggered it, and
                        // the card as the spell it's cast as (601.3).
                        Effect::may_cast(top(), true).casting_spells(
                            ObjectFilter::spell().mana_value_amount(Amount::Quantity {
                                of: Objects::Triggering,
                                what: Quantity::ManaValue,
                            }),
                        ),
                    ])),
                },
            ),
        )
        .with_text("Whenever an opponent casts a spell, you may reveal the top card of your library. If you do, you may cast that card without paying its mana cost if the two spells have the same mana value."),
    )
}
