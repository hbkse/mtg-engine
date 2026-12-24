use crate::helpers::*;
use crate::ids::ROOT_GREEVIL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Root Greevil: {2}{G}, {T}, Sacrifice this creature: Destroy all enchantments of the color of your choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROOT_GREEVIL, "Root Greevil", "{3}{G}", &["Beast"], 2, 3).with_ability(
        Ability::activated(
            vec![mana("{2}{G}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                Effect::ChooseColor,
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .chosen_color(),
                )),
            ]),
        )
        .with_text("{2}{G}, {T}, Sacrifice this creature: Destroy all enchantments of the color of your choice."),
    )
}
