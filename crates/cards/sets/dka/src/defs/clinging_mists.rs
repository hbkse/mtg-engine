use crate::helpers::*;
use crate::ids::CLINGING_MISTS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Clinging Mists: Prevent all combat damage that would be dealt this turn.
// Fateful hour — If you have 5 or less life, tap all attacking creatures. Those creatures don't untap during their controller's next untap step.
pub fn card() -> CardDefinition {
    let attacking = || Objects::Matching(ObjectFilter::creature().attacking());
    CardDefinition::instant(CLINGING_MISTS, "Clinging Mists", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 615.1a, 611.2c: a prevention effect for the rest of the
            // turn.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: Some(true),
                to: None,
                to_player: None,
                from: None,
                amount: Default::default(),
                then: None,
            })]),
            Effect::when(
                fateful_hour(),
                Effect::seq(vec![
                    Effect::Tap(attacking()),
                    Effect::doesnt_untap_during_next_untap_step(attacking(), None),
                ]),
            ),
        ]),
    )
}
