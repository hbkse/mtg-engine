use crate::ids::SELF_ASSEMBLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Self-Assembler: When this creature enters, you may search your library for an Assembly-Worker creature card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SELF_ASSEMBLER, "Self-Assembler", "{5}", &["Assembly-Worker"], 4, 4)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .subtype("Assembly-Worker"),
                    1,
                    CardDestination::Hand,
                )),
            })
            .with_text("When this creature enters, you may search your library for an Assembly-Worker creature card, reveal it, put it into your hand, then shuffle."),
        )
}
