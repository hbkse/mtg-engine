use crate::ids::FROST_BREATH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Frost Breath: Tap up to two target creatures. Those creatures don't untap during their controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FROST_BREATH, "Frost Breath", "{2}{U}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::seq(vec![
            Effect::Tap(Objects::EachTarget),
            // Rules 502.3 / 611.2a.
            Effect::doesnt_untap_during_next_untap_step(Objects::EachTarget, None),
        ]),
    )
}
