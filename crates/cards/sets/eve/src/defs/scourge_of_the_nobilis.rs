use crate::helpers::*;
use crate::ids::SCOURGE_OF_THE_NOBILIS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Scourge of the Nobilis: Enchant creature
// As long as enchanted creature is red, it gets +1/+1 and has "{R/W}: This creature gets +1/+0 until end of turn."
// As long as enchanted creature is white, it gets +1/+1 and has lifelink. (Damage dealt by the creature also causes its controller to gain that much life.)
pub fn card() -> CardDefinition {
    let is = |color: Color| Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::in_zone(FilterZone::Any).color(color),
    };
    let pump = || StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(1),
    };
    CardDefinition::aura(
        SCOURGE_OF_THE_NOBILIS,
        "Scourge of the Nobilis",
        "{2}{R/W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::as_long_as(is(Color::Red), pump()))
    .with_ability(Ability::as_long_as(
        is(Color::Red),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![mana("{R/W}")],
                    vec![],
                    Effect::Pump {
                        what: Objects::This,
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(0),
                    },
                )
                .with_text("{R/W}: This creature gets +1/+0 until end of turn."),
            ),
        },
    ))
    .with_ability(Ability::as_long_as(is(Color::White), pump()))
    .with_ability(Ability::as_long_as(
        is(Color::White),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Keyword::Lifelink)),
        },
    ))
}
