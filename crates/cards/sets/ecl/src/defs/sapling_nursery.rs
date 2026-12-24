use crate::helpers::*;
use crate::ids::SAPLING_NURSERY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sapling Nursery: Affinity for Forests (This spell costs {1} less to cast for each Forest you control.)
// Landfall — Whenever a land you control enters, create a 3/4 green Treefolk creature token with reach.
// {1}{G}, Exile this enchantment: Treefolk and Forests you control gain indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SAPLING_NURSERY, "Sapling Nursery", "{6}{G}{G}")
        .with_ability(Ability::Affinity(
            ObjectFilter::permanent().subtype("Forest"),
        ))
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                Effect::create_tokens(token("ecl", token_ids::TREEFOLK_3_4_GREEN), 1),
            )
            .with_text("Landfall — Whenever a land you control enters, create a 3/4 green Treefolk creature token with reach."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{G}"), Cost::ExileThis],
                vec![],
                Effect::gain_keyword(
                    Objects::Matching(ObjectFilter::permanent().you_control().any_of(vec![
                        ObjectFilter::permanent().subtype("Treefolk"),
                        ObjectFilter::permanent().subtype("Forest"),
                    ])),
                    Keyword::Indestructible,
                ),
            )
            .with_text("{1}{G}, Exile this enchantment: Treefolk and Forests you control gain indestructible until end of turn."),
        )
}
