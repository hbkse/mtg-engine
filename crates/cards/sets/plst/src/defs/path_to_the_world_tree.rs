use crate::helpers::*;
use crate::ids::PATH_TO_THE_WORLD_TREE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Path to the World Tree: When this enchantment enters, search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// {2}{W}{U}{B}{R}{G}, Sacrifice this enchantment: You gain 2 life and draw two cards. Target opponent loses 2 life. This enchantment deals 2 damage to up to one target creature. You create a 2/2 green Bear creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PATH_TO_THE_WORLD_TREE, "Path to the World Tree", "{1}{G}")
        .with_ability(
            Ability::when_enters(Effect::search_library(
                ObjectFilter::basic_land_card_in_library(),
                1,
                CardDestination::Hand,
            ))
            .with_text("When this enchantment enters, search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}{W}{U}{B}{R}{G}"), Cost::SacrificeThis],
                vec![
                    TargetSpec::opponent(),
                    TargetSpec::object(ObjectFilter::creature()).optional(),
                ],
                Effect::seq(vec![
                    Effect::gain_life(2),
                    Effect::draw(2),
                    lose(2, PlayerRef::Target(0)),
                    Effect::damage(2, 1),
                    Effect::create_tokens(token("khm", token_ids::BEAR_2_2_GREEN), 1),
                ]),
            )
            .with_text("{2}{W}{U}{B}{R}{G}, Sacrifice this enchantment: You gain 2 life and draw two cards. Target opponent loses 2 life. This enchantment deals 2 damage to up to one target creature. You create a 2/2 green Bear creature token."),
        )
}
