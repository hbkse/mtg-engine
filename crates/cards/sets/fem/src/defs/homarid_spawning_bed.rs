use crate::helpers::*;
use crate::ids::HOMARID_SPAWNING_BED;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Homarid Spawning Bed: {1}{U}{U}, Sacrifice a blue creature: Create X 1/1 blue Camarid creature tokens, where X is the sacrificed creature's mana value.
pub fn card() -> CardDefinition {
    // Scryfall has no Camarid token card.
    let camarid = CardDefinition::creature_token("Camarid", &[Color::Blue], &["Camarid"], 1, 1);
    CardDefinition::enchantment(HOMARID_SPAWNING_BED, "Homarid Spawning Bed", "{U}{U}")
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}{U}{U}"),
                    Cost::SacrificeMatching(
                        ObjectFilter::creature().color(Color::Blue).you_control(),
                    ),
                ],
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    camarid,
                    Amount::Quantity {
                        of: Objects::PermanentsPaidForCost,
                        what: Quantity::ManaValue,
                    },
                ),
            )
            .with_text("{1}{U}{U}, Sacrifice a blue creature: Create X 1/1 blue Camarid creature tokens, where X is the sacrificed creature's mana value."),
        )
}
