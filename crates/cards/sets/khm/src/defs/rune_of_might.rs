use crate::ids::RUNE_OF_MIGHT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rune of Might: Enchant permanent
// When this Aura enters, draw a card.
// As long as enchanted permanent is a creature, it gets +1/+1 and has trample.
// As long as enchanted permanent is an Equipment, it has "Equipped creature gets +1/+1 and has trample."
pub fn card() -> CardDefinition {
    let is_creature = || Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::creature(),
    };
    let is_equipment = || Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::permanent().subtype("Equipment"),
    };
    let bonus = || StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(1),
    };
    let trample = || StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::Keyword(Keyword::Trample)),
    };
    // The inner `attached()` is relative to the Equipment.
    let via_equipment = |inner: StaticAbility| StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::Static(inner)),
    };
    CardDefinition::aura(
        RUNE_OF_MIGHT,
        "Rune of Might",
        "{1}{G}",
        ObjectFilter::permanent(),
    )
    .with_subtypes(&["Aura", "Rune"])
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::as_long_as(is_creature(), bonus()))
    .with_ability(Ability::as_long_as(is_creature(), trample()))
    .with_ability(Ability::as_long_as(is_equipment(), via_equipment(bonus())))
    .with_ability(Ability::as_long_as(
        is_equipment(),
        via_equipment(trample()),
    ))
}
