use crate::ids::CHAMELEON_BLUR;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Chameleon Blur: Prevent all damage that creatures would deal to players this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHAMELEON_BLUR, "Chameleon Blur", "{3}{G}").spell(
        vec![],
        // Rules 615.1a, 611.2c: covers creatures that arrive later too.
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: None,
            to_player: Some(Who::Any),
            from: Some(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature)),
            amount: Default::default(),
            then: None,
        })]),
    )
}
