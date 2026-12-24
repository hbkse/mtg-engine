use crate::ids::TAKE_INTO_CUSTODY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Take into Custody: Tap target creature. It doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TAKE_INTO_CUSTODY, "Take into Custody", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Tap(Objects::Target(0)),
            Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
        ]),
    )
}
