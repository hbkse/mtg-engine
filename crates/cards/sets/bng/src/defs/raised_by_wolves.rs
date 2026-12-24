use crate::helpers::*;
use crate::ids::RAISED_BY_WOLVES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Raised by Wolves: Enchant creature
// When this Aura enters, create two 2/2 green Wolf creature tokens.
// Enchanted creature gets +1/+1 for each Wolf you control.
pub fn card() -> CardDefinition {
    let wolves = || count(ObjectFilter::permanent().subtype("Wolf").you_control());
    CardDefinition::aura(
        RAISED_BY_WOLVES,
        "Raised by Wolves",
        "{3}{G}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("bng", token_ids::WOLF_2_2_GREEN),
            2,
        ))
        .with_text("When this Aura enters, create two 2/2 green Wolf creature tokens."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: wolves(),
        toughness: wolves(),
    }))
}
