use crate::helpers::*;
use crate::ids::OPAL_TITAN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Opal Titan: When an opponent casts a creature spell, if this permanent is an enchantment, it becomes a 4/4 Giant creature with protection from each of that spell's colors.
pub fn card() -> CardDefinition {
    let ward = |color: Color| {
        Effect::when(
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::in_zone(FilterZone::Any).color(color),
            },
            Effect::Continuous {
                what: Objects::This,
                kind: ContinuousEffectKind::GainAbility(Box::new(Ability::ProtectionFrom(
                    ObjectFilter::in_zone(FilterZone::Any).color(color),
                ))),
                until_end_of_turn: false,
            },
        )
    };
    CardDefinition::enchantment(OPAL_TITAN, "Opal Titan", "{2}{W}{W}")
// Rules 608.2h / 702.16a: the spell's colors as this resolves, or as it last existed.
.with_ability(wakes(Trigger::casts(Who::Opponent, ObjectFilter::spell().with_type(CardType::Creature)), Effect::seq(vec![becomes_creature(4, 4, &["Giant"], vec![]), ward(Color::White), ward(Color::Blue), ward(Color::Black), ward(Color::Red), ward(Color::Green)]), "When an opponent casts a creature spell, if this permanent is an enchantment, it becomes a 4/4 Giant creature with protection from each of that spell's colors."))
}
