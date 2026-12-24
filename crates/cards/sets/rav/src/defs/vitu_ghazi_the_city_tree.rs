use crate::helpers::*;
use crate::ids::VITU_GHAZI_THE_CITY_TREE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;

// Vitu-Ghazi, the City-Tree: {T}: Add {C}.
// {2}{G}{W}, {T}: Create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    CardDefinition::land(VITU_GHAZI_THE_CITY_TREE, "Vitu-Ghazi, the City-Tree")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{G}{W}"), Cost::Tap],
                vec![],
                Effect::create_tokens(token("rav", token_ids::SAPROLING), 1),
            )
            .with_text("{2}{G}{W}, {T}: Create a 1/1 green Saproling creature token."),
        )
}
