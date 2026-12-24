use crate::helpers::*;
use crate::ids::GLARE_OF_SUBDUAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Glare of Subdual: Tap an untapped creature you control: Tap target artifact or creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GLARE_OF_SUBDUAL, "Glare of Subdual", "{2}{G}{W}").with_ability(
        Ability::activated(
            vec![Cost::tap_matching(creatures_you_control().tapped(false), 1)],
            vec![TargetSpec::object(artifact_or_creature())],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Tap an untapped creature you control: Tap target artifact or creature."),
    )
}
