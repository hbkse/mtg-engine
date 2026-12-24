use crate::helpers::*;
use crate::ids::MARTYR_OF_ASHES;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Martyr of Ashes: {2}, Reveal X red cards from your hand, Sacrifice this creature: This creature deals X damage to each creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MARTYR_OF_ASHES, "Martyr of Ashes", "{R}", &["Human", "Shaman"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    // Rule 107.3a: X is the number of cards revealed.
                    Cost::reveal_x_cards(ObjectFilter::card_in_hand().you_own().color(Color::Red)),
                    Cost::SacrificeThis,
                ],
                vec![],
                // Rule 608.2h: it deals the damage as it last existed.
                Effect::DealDamage {
                    from: Objects::PaidForCost,
                    to: DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
                    amount: Amount::X,
                },
            )
            .with_text("{2}, Reveal X red cards from your hand, Sacrifice this creature: This creature deals X damage to each creature without flying."),
        )
}
