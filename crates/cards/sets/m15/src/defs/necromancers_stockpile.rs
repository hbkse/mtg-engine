use crate::helpers::*;
use crate::ids::NECROMANCERS_STOCKPILE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Necromancer's Stockpile: {1}{B}, Discard a creature card: Draw a card. If the discarded card was a Zombie card, create a tapped 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        NECROMANCERS_STOCKPILE,
        "Necromancer's Stockpile",
        "{1}{B}",
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::DiscardMatching(ObjectFilter::card_in_hand().with_type(Creature)),
            ],
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                // Rule 400.7j: the discarded card, wherever it went (its
                // owner's graveyard, or exile by madness, 702.35a).
                Effect::when(
                    Condition::Matches {
                        what: Objects::PaidForCost,
                        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Zombie"),
                    },
                    Effect::CreateTokens {
                        player: PlayerRef::Controller,
                        token: Box::new(token("m15", token_ids::ZOMBIE_2_2_BLACK)),
                        count: Amount::Fixed(1),
                        tapped: true,
                        counters: vec![],
                        attached_to: None,
                    },
                ),
            ]),
        )
        .with_text("{1}{B}, Discard a creature card: Draw a card. If the discarded card was a Zombie card, create a tapped 2/2 black Zombie creature token."),
    )
}
