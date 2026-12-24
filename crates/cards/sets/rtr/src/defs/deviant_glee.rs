use crate::helpers::*;
use crate::ids::DEVIANT_GLEE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Deviant Glee: Enchant creature
// Enchanted creature gets +2/+1 and has "{R}: This creature gains trample until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DEVIANT_GLEE,
        "Deviant Glee",
        "{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![mana("{R}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Trample),
            )
            .with_text("{R}: This creature gains trample until end of turn."),
        ),
    }))
}
