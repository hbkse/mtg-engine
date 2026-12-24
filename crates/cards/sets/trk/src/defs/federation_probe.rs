use crate::ids::FEDERATION_PROBE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Federation Probe: Flying
// When this creature enters, choose one —
// • Target creature gets +1/+1 until end of turn.
// • Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEDERATION_PROBE,
        "Federation Probe",
        "{U}",
        &["Construct"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (vec![TargetSpec::creature()], Effect::pump(0, 1, 1)),
                (vec![], Effect::surveil(1)),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —"),
    )
}
