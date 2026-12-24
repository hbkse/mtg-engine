use crate::helpers::*;
use crate::ids::NEMATA_GROVE_GUARDIAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Nemata, Grove Guardian: {2}{G}: Create a 1/1 green Saproling creature token.
// Sacrifice a Saproling: Saproling creatures get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEMATA_GROVE_GUARDIAN,
        "Nemata, Grove Guardian",
        "{4}{G}{G}",
        &["Treefolk"],
        4,
        5,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}")],
            vec![],
            Effect::create_tokens(token("inv", token_ids::SAPROLING), 1),
        )
        .with_text("{2}{G}: Create a 1/1 green Saproling creature token."),
    )
    .with_ability(
        Ability::activated(
            // Rule 109.2: any Saproling permanent.
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Saproling").you_control(),
            )],
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().subtype("Saproling")),
                power: 1.into(),
                toughness: 1.into(),
            },
        )
        .with_text("Sacrifice a Saproling: Saproling creatures get +1/+1 until end of turn."),
    )
}
