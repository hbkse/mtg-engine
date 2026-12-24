use crate::helpers::*;
use crate::ids::TALONS_OF_FALKENRATH;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Talons of Falkenrath: Flash (You may cast this spell any time you could cast an instant.)
// Enchant creature
// Enchanted creature has "{1}{R}: This creature gets +2/+0 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TALONS_OF_FALKENRATH,
        "Talons of Falkenrath",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(vec![mana("{1}{R}")], vec![], Effect::pump_self(2, 0))
                .with_text("{1}{R}: This creature gets +2/+0 until end of turn."),
        ),
    }))
}
