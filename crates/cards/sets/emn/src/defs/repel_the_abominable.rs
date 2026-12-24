use crate::ids::REPEL_THE_ABOMINABLE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Repel the Abominable: Prevent all damage that would be dealt this turn by non-Human sources.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REPEL_THE_ABOMINABLE, "Repel the Abominable", "{1}{W}").spell(
        vec![],
        // Rules 615.1a, 611.2c: covers sources that arrive later too.
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: None,
            to_player: None,
            from: Some(ObjectFilter::in_zone(FilterZone::Any).not_subtype("Human")),
            amount: Default::default(),
            then: None,
        })]),
    )
}
