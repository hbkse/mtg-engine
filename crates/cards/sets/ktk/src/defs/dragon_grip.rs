use crate::helpers::*;
use crate::ids::DRAGON_GRIP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Dragon Grip: Ferocious — If you control a creature with power 4 or greater, you may cast this spell as though it had flash. (You may cast it any time you could cast an instant.)
// Enchant creature
// Enchanted creature gets +2/+0 and has first strike.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DRAGON_GRIP,
        "Dragon Grip",
        "{2}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::FlashIf(ferocious()))
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
    }))
}
