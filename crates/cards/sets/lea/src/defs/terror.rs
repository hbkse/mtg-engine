use crate::ids::TERROR;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Terror: Destroy target nonartifact, nonblack creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TERROR, "Terror", "{1}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature()
                .not_type(CardType::Artifact)
                .not_color(Color::Black),
        )],
        Effect::destroy_no_regeneration(Objects::Target(0)),
    )
}
