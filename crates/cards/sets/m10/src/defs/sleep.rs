use crate::ids::SLEEP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sleep: Tap all creatures target player controls. Those creatures don't untap during that player's next untap step.
pub fn card() -> CardDefinition {
    let theirs = || Objects::Matching(ObjectFilter::creature().controlled_by_target(0));
    CardDefinition::sorcery(SLEEP, "Sleep", "{2}{U}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::Tap(theirs()),
            // Rules 502.3 / 611.2a: through that player's next untap step.
            Effect::doesnt_untap_during_next_untap_step(theirs(), Some(PlayerRef::Target(0))),
        ]),
    )
}
