use crate::helpers::*;
use crate::ids::HAZARDOUS_BLAST;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};

// Hazardous Blast: Hazardous Blast deals 1 damage to each creature your opponents control. Creatures your opponents control can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HAZARDOUS_BLAST, "Hazardous Blast", "{3}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(opponents_creature()),
                amount: Amount::Fixed(1),
            },
            // Rule 611.2c: it changes the rules rather than characteristics,
            // so it covers creatures that arrive later this turn too.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                filter: opponents_creature(),
                restriction: Restriction::CantBlock,
            })]),
        ]),
    )
}
