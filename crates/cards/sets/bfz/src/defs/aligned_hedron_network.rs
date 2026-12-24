use crate::ids::ALIGNED_HEDRON_NETWORK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Aligned Hedron Network: When this artifact enters, exile all creatures with power 5 or greater until this artifact leaves the battlefield. (Those creatures return under their owners' control.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ALIGNED_HEDRON_NETWORK, "Aligned Hedron Network", "{4}").with_ability(
        Ability::when_enters(Effect::ExileUntilLeaves {
            what: Objects::Matching(ObjectFilter::creature().min_power(5)),
            until: Objects::This,
        })
        .with_text("When this artifact enters, exile all creatures with power 5 or greater until this artifact leaves the battlefield. (Those creatures return under their owners' control.)"),
    )
}
