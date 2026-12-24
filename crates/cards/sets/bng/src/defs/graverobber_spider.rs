use crate::helpers::*;
use crate::ids::GRAVEROBBER_SPIDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Graverobber Spider: Reach
// {3}{B}: This creature gets +X/+X until end of turn, where X is the number of creature cards in your graveyard. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRAVEROBBER_SPIDER, "Graverobber Spider", "{3}{G}", &["Spider"], 2, 4)
        .with_keywords(&[Keyword::Reach])
        .with_ability(
            Ability::activated_once_per_turn(
                vec![mana("{3}{B}")],
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: count(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Creature)
                            .you_own(),
                    ),
                    toughness: count(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Creature)
                            .you_own(),
                    ),
                },
            )
            .with_text("{3}{B}: This creature gets +X/+X until end of turn, where X is the number of creature cards in your graveyard. Activate only once each turn."),
        )
}
