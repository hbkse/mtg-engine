use crate::helpers::*;
use crate::ids::SNAPCASTER_MAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Snapcaster Mage: Flash
// When this creature enters, target instant or sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to its mana cost. (You may cast that card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SNAPCASTER_MAGE, "Snapcaster Mage", "{1}{U}", &["Human", "Wizard"], 2, 1)
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
            Effect::GainFlashbackForManaCost {
                what: Objects::Target(0),
            },
        )
        .with_text("When this creature enters, target instant or sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to its mana cost."))
}
