use crate::ids::TENZA_GODOS_MAUL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Tenza, Godo's Maul: Equipped creature gets +1/+1. As long as it's legendary, it gets an additional +2/+2. As long as it's red, it has trample.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    let when = |filter: ObjectFilter| Condition::Matches {
        what: Objects::Attached,
        filter,
    };
    CardDefinition::artifact(TENZA_GODOS_MAUL, "Tenza, Godo's Maul", "{3}")
        .with_subtypes(&["Equipment"])
        .legendary()
        .with_ability(Ability::equip("{1}"))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::as_long_as(
            when(ObjectFilter::creature().supertype(Supertype::Legendary)),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        ))
        .with_ability(Ability::as_long_as(
            when(ObjectFilter::creature().color(Color::Red)),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached(),
                ability: Box::new(Ability::Keyword(Keyword::Trample)),
            },
        ))
}
