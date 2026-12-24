use crate::ids::PSYCHIC_VORTEX;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Psychic Vortex: Cumulative upkeep—Draw a card. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// At the beginning of your end step, sacrifice a land and discard your hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PSYCHIC_VORTEX, "Psychic Vortex", "{2}{U}{U}")
        .with_ability(Ability::cumulative_upkeep_with(
            ResolutionCost::Perform {
                effect: Box::new(Effect::draw(1)),
                payable: None,
            },
            "Cumulative upkeep—Draw a card.",
        ))
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::seq(vec![
                    Effect::PlayerSacrifices {
                        player: PlayerRef::Controller,
                        filter: ObjectFilter::permanent().with_type(CardType::Land),
                        count: Amount::Fixed(1),
                    },
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: None,
                    },
                ]),
            )
            .with_text(
                "At the beginning of your end step, sacrifice a land and discard your hand.",
            ),
        )
}
