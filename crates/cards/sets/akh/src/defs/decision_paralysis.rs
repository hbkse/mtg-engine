use crate::ids::DECISION_PARALYSIS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Decision Paralysis: Tap up to two target creatures. Those creatures don't untap during their controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DECISION_PARALYSIS, "Decision Paralysis", "{3}{U}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::seq(vec![
            Effect::Tap(Objects::EachTarget),
            // Rules 502.3 / 611.2a.
            Effect::doesnt_untap_during_next_untap_step(Objects::EachTarget, None),
        ]),
    )
}
