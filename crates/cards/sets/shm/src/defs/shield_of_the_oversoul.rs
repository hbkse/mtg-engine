use crate::helpers::*;
use crate::ids::SHIELD_OF_THE_OVERSOUL;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Shield of the Oversoul: Enchant creature
// As long as enchanted creature is green, it gets +1/+1 and has indestructible. (Damage and effects that say "destroy" don't destroy it. If its toughness is 0 or less, it still dies.)
// As long as enchanted creature is white, it gets +1/+1 and has flying.
pub fn card() -> CardDefinition {
    let is = |c: Color| Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::in_zone(FilterZone::Any).color(c),
    };
    let pump = || StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(1),
    };
    let grant = |k: Keyword| StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::Keyword(k)),
    };
    CardDefinition::aura(
        SHIELD_OF_THE_OVERSOUL,
        "Shield of the Oversoul",
        "{2}{G/W}",
        ObjectFilter::creature(),
    )
    .with_ability(self_static(is(Color::Green), pump()))
    .with_ability(self_static(
        is(Color::Green),
        grant(Keyword::Indestructible),
    ))
    .with_ability(self_static(is(Color::White), pump()))
    .with_ability(self_static(is(Color::White), grant(Keyword::Flying)))
}
