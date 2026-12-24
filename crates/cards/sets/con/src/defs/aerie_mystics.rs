use crate::helpers::*;
use crate::ids::AERIE_MYSTICS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Aerie Mystics: Flying
// {1}{G}{U}: Creatures you control gain shroud until end of turn. (They can't be the targets of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(AERIE_MYSTICS, "Aerie Mystics", "{4}{W}", &["Bird", "Wizard"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{1}{G}{U}")],
                vec![],
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Shroud),
            )
            .with_text("{1}{G}{U}: Creatures you control gain shroud until end of turn. (They can't be the targets of spells or abilities.)"),
        )
}
