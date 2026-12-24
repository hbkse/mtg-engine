use crate::ids::RUNE_OF_SPEED;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rune of Speed: Enchant permanent
// When this Aura enters, draw a card.
// As long as enchanted permanent is a creature, it gets +1/+0 and has haste.
// As long as enchanted permanent is an Equipment, it has "Equipped creature gets +1/+0 and has haste."
pub fn card() -> CardDefinition {
    let bonus = || StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(0),
    };
    let haste = || StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::Keyword(Keyword::Haste)),
    };
    let creature = || Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::creature(),
    };
    let equipment = || Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::permanent().subtype("Equipment"),
    };
    CardDefinition::aura(
        RUNE_OF_SPEED,
        "Rune of Speed",
        "{1}{R}",
        ObjectFilter::permanent(),
    )
    .with_subtypes(&["Aura", "Rune"])
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::as_long_as(creature(), bonus()))
    .with_ability(Ability::as_long_as(creature(), haste()))
    .with_ability(Ability::as_long_as(
        equipment(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Static(bonus())),
        },
    ))
    .with_ability(Ability::as_long_as(
        equipment(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Static(haste())),
        },
    ))
}
