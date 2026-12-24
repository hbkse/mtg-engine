use crate::helpers::*;
use crate::ids::BEETLEFORM_MAGE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Beetleform Mage: {G}{U}: This creature gets +2/+2 and gains flying until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BEETLEFORM_MAGE, "Beetleform Mage", "{1}{G}{U}", &["Human", "Insect", "Wizard"], 2, 2).with_ability(
        Ability::activated(
            vec![mana("{G}{U}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(2, 2),
                Effect::gain_keyword(Objects::This, Keyword::Flying),
            ]),
        )
        .activate_only_once_each_turn()
        .with_text("{G}{U}: This creature gets +2/+2 and gains flying until end of turn. Activate only once each turn."),
    )
}
