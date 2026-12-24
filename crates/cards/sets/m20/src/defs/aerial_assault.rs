use crate::helpers::*;
use crate::ids::AERIAL_ASSAULT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aerial Assault: Destroy target tapped creature. You gain 1 life for each creature you control with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AERIAL_ASSAULT, "Aerial Assault", "{2}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(creatures_you_control().with_keyword(Keyword::Flying)),
            },
        ]),
    )
}
