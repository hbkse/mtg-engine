use crate::helpers::*;
use crate::ids::EMBARGO;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Embargo: Nonland permanents don't untap during their controllers' untap steps.
// At the beginning of your upkeep, you lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(EMBARGO, "Embargo", "{3}{U}")
        // Rule 502.3: a restriction on the untap step's untapping.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: nonland_permanent(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(2),
                },
            )
            .with_text("At the beginning of your upkeep, you lose 2 life."),
        )
}
