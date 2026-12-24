use crate::helpers::*;
use crate::ids::INTERVENTION_PACT;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Intervention Pact: The next time a source of your choice would deal damage to you this turn, prevent that damage. You gain life equal to the damage prevented this way.
// At the beginning of your next upkeep, pay {1}{W}{W}. If you don't, you lose the game.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INTERVENTION_PACT, "Intervention Pact", "{0}")
        // A white color indicator (no mana cost to give it a color).
        .with_color_indicator(&[Color::White])
        .spell(
            vec![],
            Effect::seq(vec![
                // Any source, a spell too (rule 609.7).
                Effect::prevent_next_from_chosen_source(
                    ObjectFilter::in_zone(FilterZone::Any),
                    Some(Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::EventAmount,
                    }),
                ),
                Effect::delayed(
                    DelayedAt::NextTime(Box::new(Trigger::your_upkeep())),
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Mana {
                            mana: cost("{1}{W}{W}"),
                            life: 0,
                        },
                        then: None,
                        otherwise: Some(Box::new(Effect::LoseGame {
                            player: PlayerRef::Controller,
                        })),
                    },
                ),
            ]),
        )
}
