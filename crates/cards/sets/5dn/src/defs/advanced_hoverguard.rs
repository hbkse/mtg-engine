use crate::helpers::*;
use crate::ids::ADVANCED_HOVERGUARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Advanced Hoverguard: Flying
// {U}: This creature gains shroud until end of turn. (It can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ADVANCED_HOVERGUARD, "Advanced Hoverguard", "{3}{U}", &["Drone"], 2, 2)
.with_keywords(&[Keyword::Flying])
.with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Shroud),
        )
        .with_text("{U}: This creature gains shroud until end of turn. (It can't be the target of spells or abilities.)"),
    )
}
