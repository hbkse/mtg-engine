use crate::ids::HAVOC_FESTIVAL;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Havoc Festival: Players can't gain life.
// At the beginning of each player's upkeep, that player loses half their life, rounded up.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HAVOC_FESTIVAL, "Havoc Festival", "{4}{B}{R}")
        .with_ability(Ability::Static(StaticAbility::cant_gain_life(Who::Any)))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::Triggering,
                    // Rule 107.1a: rounded up.
                    amount: Amount::Half {
                        of: Box::new(Amount::LifeOf(PlayerRef::Triggering)),
                        round_up: true,
                    },
                },
            )
            .with_text("At the beginning of each player's upkeep, that player loses half their life, rounded up."),
        )
}
