use crate::ids::LUMINESCE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Luminesce: Prevent all damage that black sources and red sources would deal this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LUMINESCE, "Luminesce", "{W}").spell(
        vec![],
        // Rules 615.1a, 611.2c: a prevention effect for the rest of the
        // turn, judging each source's color as it would deal damage.
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: None,
            to_player: None,
            from: Some(
                ObjectFilter::in_zone(FilterZone::Any)
                    .color(Color::Black)
                    .color(Color::Red),
            ),
            amount: Default::default(),
            then: None,
        })]),
    )
}
