use crate::ids::THURID_MARE_OF_DESTINY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Thurid, Mare of Destiny: Flying, lifelink
// Whenever you cast a Pegasus, Unicorn, or Horse creature spell, copy it. (The copy becomes a token.)
// Other Pegasi, Unicorns, and Horses you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THURID_MARE_OF_DESTINY,
        "Thurid, Mare of Destiny",
        "{2}{W}{W}",
        &["Pegasus"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .subtype("Pegasus")
                    .subtype("Unicorn")
                    .subtype("Horse"),
            ),
            vec![],
            // The copy keeps the spell's targets, if it has any (707.10).
            Effect::copy_spell_same_targets(Objects::Triggering),
        )
        .with_text("Whenever you cast a Pegasus, Unicorn, or Horse creature spell, copy it."),
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Pegasus")
            .subtype("Unicorn")
            .subtype("Horse")
            .you_control()
            .other(),
        1,
        1,
    ))
}
