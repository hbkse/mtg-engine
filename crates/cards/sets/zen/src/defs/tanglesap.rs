use crate::ids::TANGLESAP;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Tanglesap: Prevent all combat damage that would be dealt this turn by creatures without trample.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TANGLESAP, "Tanglesap", "{1}{G}").spell(
        vec![],
        // Rules 615.1a, 611.2c: covers creatures that arrive later too.
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
            combat: Some(true),
            to: None,
            to_player: None,
            from: Some(ObjectFilter::creature().without_keyword(Keyword::Trample)),
            amount: Default::default(),
            then: None,
        })]),
    )
}
