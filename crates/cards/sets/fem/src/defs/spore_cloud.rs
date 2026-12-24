use crate::ids::SPORE_CLOUD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Spore Cloud: Tap all blocking creatures. Prevent all combat damage that would be dealt this turn. Each attacking creature and each blocking creature doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    let fighting = || ObjectFilter::creature().in_combat();
    CardDefinition::instant(SPORE_CLOUD, "Spore Cloud", "{1}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Tap(Objects::Matching(ObjectFilter::creature().is_blocking())),
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: Some(true),
                to: None,
                to_player: None,
                from: None,
                amount: Default::default(),
                then: None,
            })]),
            Effect::doesnt_untap_during_next_untap_step(Objects::Matching(fighting()), None),
        ]),
    )
}
