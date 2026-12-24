use crate::helpers::*;
use crate::ids::BOUNCERS_BEATDOWN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Bouncer's Beatdown: This spell costs {2} less to cast if it targets a black permanent.
// Bouncer's Beatdown deals X damage to target creature or planeswalker, where X is the greatest power among creatures you control. If that creature or planeswalker would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BOUNCERS_BEATDOWN, "Bouncer's Beatdown", "{2}{G}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
            }),
        })
        .spell(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::seq(vec![
                exile_instead_of_dying(0),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Aggregate {
                        over: Objects::Matching(creatures_you_control()),
                        what: Aggregate::GreatestPower,
                    },
                },
            ]),
        )
}
