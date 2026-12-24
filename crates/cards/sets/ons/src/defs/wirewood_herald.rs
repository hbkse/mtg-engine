use crate::helpers::*;
use crate::ids::WIREWOOD_HERALD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Wirewood Herald: When this creature dies, you may search your library for an Elf card, reveal that card, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WIREWOOD_HERALD, "Wirewood Herald", "{1}{G}", &["Elf"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                may_search_to_hand(library_card("Elf")),
            )
            .with_text("When this creature dies, you may search your library for an Elf card, reveal that card, put it into your hand, then shuffle."),
        )
}
