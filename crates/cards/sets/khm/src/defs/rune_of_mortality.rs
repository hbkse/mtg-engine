use crate::ids::RUNE_OF_MORTALITY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rune of Mortality: Enchant permanent
// When this Aura enters, draw a card.
// As long as enchanted permanent is a creature, it has deathtouch.
// As long as enchanted permanent is an Equipment, it has "Equipped creature has deathtouch."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        RUNE_OF_MORTALITY,
        "Rune of Mortality",
        "{1}{B}",
        ObjectFilter::permanent(),
    )
    .with_subtypes(&["Aura", "Rune"])
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::Attached,
            filter: ObjectFilter::creature(),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Keyword::Deathtouch)),
        },
    ))
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::Attached,
            filter: ObjectFilter::permanent().subtype("Equipment"),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Static(StaticAbility::GrantAbility {
                filter: ObjectFilter::attached(),
                ability: Box::new(Ability::Keyword(Keyword::Deathtouch)),
            })),
        },
    ))
}
