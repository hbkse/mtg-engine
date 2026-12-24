use crate::ids::SUNFALL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sunfall: Exile all creatures. Incubate X, where X is the number of creatures exiled this way. (Create an Incubator token with X +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SUNFALL, "Sunfall", "{3}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(ObjectFilter::creature())).named("exiled"),
            // Incubate 0 still creates the token (ruling).
            Effect::incubate(Amount::named("exiled")),
        ]),
    )
}
