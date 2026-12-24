use crate::helpers::*;
use crate::ids::HAIL_STORM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Hail Storm: Hail Storm deals 2 damage to each attacking creature and 1 damage to you and each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HAIL_STORM, "Hail Storm", "{1}{G}{G}").spell(
        vec![],
        // Rule 120.4d: all of it at once.
        Effect::damage_at_once(
            Objects::This,
            vec![
                (
                    DamageTo::Each(ObjectFilter::creature().attacking()),
                    Amount::Fixed(2),
                ),
                (DamageTo::Players(PlayerRef::Controller), Amount::Fixed(1)),
                (DamageTo::Each(creatures_you_control()), Amount::Fixed(1)),
            ],
        ),
    )
}
