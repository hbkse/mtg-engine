use crate::ids::YOMIJI_WHO_BARS_THE_WAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Yomiji, Who Bars the Way: Whenever a legendary permanent other than Yomiji is put into a graveyard from the battlefield, return that card to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(YOMIJI_WHO_BARS_THE_WAY, "Yomiji, Who Bars the Way", "{5}{W}{W}", &["Spirit"], 4, 4)
.legendary()
.with_ability(Ability::triggered(Trigger::put_into_graveyard_from(ObjectFilter::permanent().supertype(Supertype::Legendary).other(), FilterZone::Battlefield), vec![], Effect::ReturnToHand(Objects::Triggering)).with_text("Whenever a legendary permanent other than Yomiji is put into a graveyard from the battlefield, return that card to its owner's hand."))
}
