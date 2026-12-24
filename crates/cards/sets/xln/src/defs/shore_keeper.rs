use crate::helpers::*;
use crate::ids::SHORE_KEEPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Shore Keeper: {7}{U}, {T}, Sacrifice this creature: Draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHORE_KEEPER, "Shore Keeper", "{U}", &["Trilobite"], 0, 3)
        .with_ability(
            Ability::activated(
                vec![mana("{7}{U}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::draw(3),
            )
            .with_text("{7}{U}, {T}, Sacrifice this creature: Draw three cards."),
        )
}
