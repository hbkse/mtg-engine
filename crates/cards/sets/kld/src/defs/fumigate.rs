use crate::ids::FUMIGATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Fumigate: Destroy all creatures. You gain 1 life for each creature destroyed this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FUMIGATE, "Fumigate", "{3}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())).named("destroyed"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("destroyed"),
            },
        ]),
    )
}
