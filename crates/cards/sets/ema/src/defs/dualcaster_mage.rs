use crate::helpers::*;
use crate::ids::DUALCASTER_MAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dualcaster Mage: Flash
// When this creature enters, copy target instant or sorcery spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DUALCASTER_MAGE, "Dualcaster Mage", "{1}{R}{R}", &["Human", "Wizard"], 2, 2)
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(instant_or_sorcery_spell())],
            Effect::copy_spell(0),
        )
        .with_text("When this creature enters, copy target instant or sorcery spell. You may choose new targets for the copy."),
    )
}
