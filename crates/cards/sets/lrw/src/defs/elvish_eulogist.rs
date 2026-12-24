use crate::helpers::*;
use crate::ids::ELVISH_EULOGIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Elvish Eulogist: Sacrifice this creature: You gain 1 life for each Elf card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_EULOGIST,
        "Elvish Eulogist",
        "{G}",
        &["Elf", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            // Counted as it resolves, so the Eulogist itself is in the graveyard.
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(ObjectFilter::card_in_graveyard().subtype("Elf").you_own()),
            },
        )
        .with_text("Sacrifice this creature: You gain 1 life for each Elf card in your graveyard."),
    )
}
