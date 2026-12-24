use crate::helpers::*;
use crate::ids::PURSUIT_OF_FLIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pursuit of Flight: Enchant creature
// Enchanted creature gets +2/+2 and has "{U}: This creature gains flying until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PURSUIT_OF_FLIGHT,
        "Pursuit of Flight",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![mana("{U}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Flying),
            )
            .with_text("{U}: This creature gains flying until end of turn."),
        ),
    }))
}
