use crate::helpers::*;
use crate::ids::RETRACTION_HELIX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Retraction Helix: Until end of turn, target creature gains "{T}: Return target nonland permanent to its owner's hand."
pub fn card() -> CardDefinition {
    CardDefinition::instant(RETRACTION_HELIX, "Retraction Helix", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::until_end_of_turn(
            Objects::Target(0),
            mtg_engine_core::state::ContinuousEffectKind::GainAbility(Box::new(
                Ability::activated(
                    vec![Cost::Tap],
                    vec![TargetSpec::object(nonland_permanent())],
                    Effect::ReturnToHand(Objects::Target(0)),
                )
                .with_text("{T}: Return target nonland permanent to its owner's hand."),
            )),
        ),
    )
}
