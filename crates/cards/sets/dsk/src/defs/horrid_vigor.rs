use crate::ids::HORRID_VIGOR;
use mtg_engine_core::ability::Keyword::{Deathtouch, Indestructible};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Horrid Vigor: Target creature gains deathtouch and indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HORRID_VIGOR, "Horrid Vigor", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Deathtouch),
            Effect::gain_keyword(Objects::Target(0), Indestructible),
        ]),
    )
}
