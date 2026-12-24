use crate::ids::MOON_BLESSED_CLERIC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Moon-Blessed Cleric: Divine Intervention — When this creature enters, you may search your library for an enchantment card, reveal it, then shuffle and put that card on top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOON_BLESSED_CLERIC, "Moon-Blessed Cleric", "{2}{W}", &["Human", "Elf", "Cleric"], 3, 2)
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![],
        Effect::Optional { effect: Box::new(Effect::search_library(ObjectFilter::card_in_library().with_type(CardType::Enchantment), 1, CardDestination::TopOfLibrary)) },
    )
    .with_text("Divine Intervention — When this creature enters, you may search your library for an enchantment card, reveal it, then shuffle and put that card on top."))
}
