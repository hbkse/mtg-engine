use crate::helpers::*;
use crate::ids::FAVORABLE_DESTINY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Favorable Destiny: Enchant creature
// Enchanted creature gets +1/+2 as long as it's white.
// Enchanted creature has shroud as long as its controller controls another creature. (It can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FAVORABLE_DESTINY,
        "Favorable Destiny",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached().color(Color::White),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(2),
    }))
    .with_ability(Ability::as_long_as(
        one_exists(
            ObjectFilter::creature()
                .controlled_by_controller_of_attached()
                .except(ObjectFilter::attached()),
        ),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Keyword::Shroud)),
        },
    ))
}
