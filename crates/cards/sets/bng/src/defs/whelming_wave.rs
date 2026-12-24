use crate::ids::WHELMING_WAVE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Whelming Wave: Return all creatures to their owners' hands except for Krakens, Leviathans, Octopuses, and Serpents.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WHELMING_WAVE, "Whelming Wave", "{2}{U}{U}").spell(
        vec![],
        Effect::ReturnToHand(Objects::Matching(
            ObjectFilter::creature()
                .not_subtype("Kraken")
                .not_subtype("Leviathan")
                .not_subtype("Octopus")
                .not_subtype("Serpent"),
        )),
    )
}
