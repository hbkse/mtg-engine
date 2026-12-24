use crate::ids::SPIRITUAL_ASYLUM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Spiritual Asylum: Creatures and lands you control have shroud. (They can't be the targets of spells or abilities.)
// When a creature you control attacks, sacrifice this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPIRITUAL_ASYLUM, "Spiritual Asylum", "{2}{W}{W}")
        .with_ability(Ability::grant(
            ObjectFilter::permanent()
                .any_type(&[CardType::Creature, CardType::Land])
                .you_control(),
            Keyword::Shroud,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::creature().you_control()),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("When a creature you control attacks, sacrifice this enchantment."),
        )
}
