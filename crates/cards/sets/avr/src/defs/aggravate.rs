use crate::ids::AGGRAVATE;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Aggravate: Aggravate deals 1 damage to each creature target player controls. Each creature dealt damage this way attacks this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AGGRAVATE, "Aggravate", "{3}{R}{R}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().controlled_by_target(0)),
                amount: Amount::Fixed(1),
            }
            .named("damaged"),
            Effect::restrict(
                Objects::Matching(ObjectFilter::creature().among(Objects::named("damaged"))),
                Restriction::attacks_this_turn_if_able(),
            ),
        ]),
    )
}
