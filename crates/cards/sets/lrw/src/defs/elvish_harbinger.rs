use crate::helpers::*;
use crate::ids::ELVISH_HARBINGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Elvish Harbinger: When this creature enters, you may search your library for an Elf card, reveal it, then shuffle and put that card on top.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_HARBINGER,
        "Elvish Harbinger",
        "{2}{G}",
        &["Elf", "Druid"],
        1,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library().subtype("Elf"),
                1,
                CardDestination::TopOfLibrary,
            )),
        })
        .with_text("When this creature enters, you may search your library for an Elf card, reveal it, then shuffle and put that card on top."),
    )
    .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
