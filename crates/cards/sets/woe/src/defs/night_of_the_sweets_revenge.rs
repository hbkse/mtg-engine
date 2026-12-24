use crate::helpers::*;
use crate::ids::NIGHT_OF_THE_SWEETS_REVENGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Night of the Sweets' Revenge: When this enchantment enters, create a Food token.
// Foods you control have "{T}: Add {G}."
// {5}{G}{G}, Sacrifice this enchantment: Creatures you control get +X/+X until end of turn, where X is the number of Foods you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let foods = || ObjectFilter::permanent().subtype("Food").you_control();
    CardDefinition::enchantment(
        NIGHT_OF_THE_SWEETS_REVENGE,
        "Night of the Sweets' Revenge",
        "{3}{G}",
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("woe", token_ids::FOOD), 1))
            .with_text("When this enchantment enters, create a Food token."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: foods(),
        ability: Box::new(tap_mana_ability(Effect::add_mana(ManaType::Green))),
    }))
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{5}{G}{G}"), Cost::SacrificeThis],
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: count(foods()),
                toughness: count(foods()),
            },
        )
        .with_text("{5}{G}{G}, Sacrifice this enchantment: Creatures you control get +X/+X until end of turn, where X is the number of Foods you control. Activate only as a sorcery."),
    )
}
