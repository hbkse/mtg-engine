use crate::ids::GIFT_OF_THE_DEITY;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Gift of the Deity: Enchant creature
// As long as enchanted creature is black, it gets +1/+1 and has deathtouch. (Any amount of damage it deals to a creature is enough to destroy that creature.)
// As long as enchanted creature is green, it gets +1/+1 and all creatures able to block it do so.
pub fn card() -> CardDefinition {
    let is = |color: Color| Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::creature().color(color),
    };
    let pump = || StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(1),
    };
    CardDefinition::aura(
        GIFT_OF_THE_DEITY,
        "Gift of the Deity",
        "{4}{B/G}",
        ObjectFilter::creature(),
    )
    // Each condition is separate: a black-and-green creature gets both.
    .with_ability(Ability::as_long_as(is(Color::Black), pump()))
    .with_ability(Ability::as_long_as(
        is(Color::Black),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Keyword::Deathtouch)),
        },
    ))
    .with_ability(Ability::as_long_as(is(Color::Green), pump()))
    .with_ability(Ability::as_long_as(
        is(Color::Green),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::AllAbleToBlockDoSo,
        },
    ))
}
