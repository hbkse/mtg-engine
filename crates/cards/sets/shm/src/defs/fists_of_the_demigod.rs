use crate::helpers::*;
use crate::ids::FISTS_OF_THE_DEMIGOD;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Fists of the Demigod: Enchant creature
// As long as enchanted creature is black, it gets +1/+1 and has wither. (It deals damage to creatures in the form of -1/-1 counters.)
// As long as enchanted creature is red, it gets +1/+1 and has first strike.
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
        FISTS_OF_THE_DEMIGOD,
        "Fists of the Demigod",
        "{1}{B/R}",
        ObjectFilter::creature(),
    )
    .with_ability(self_static(is(Color::Black), pump()))
    .with_ability(self_static(is(Color::Black), grant(Keyword::Wither)))
    .with_ability(self_static(is(Color::Red), pump()))
    .with_ability(self_static(is(Color::Red), grant(Keyword::FirstStrike)))
}
