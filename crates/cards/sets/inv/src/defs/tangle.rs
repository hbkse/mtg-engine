use crate::ids::TANGLE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tangle: Prevent all combat damage that would be dealt this turn.
// Each attacking creature doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TANGLE, "Tangle", "{1}{G}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 615.1a, 611.2c: a prevention effect for the rest of the turn.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: Some(true),
                to: None,
                to_player: None,
                from: None,
                amount: Default::default(),
                then: None,
            })]),
            Effect::doesnt_untap_during_next_untap_step(
                Objects::Matching(ObjectFilter::creature().attacking()),
                None,
            ),
        ]),
    )
}
