use crate::ids::PSYCHIC_POSSESSION;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::turn::Step;

// Psychic Possession: Enchant opponent
// Skip your draw step.
// Whenever enchanted opponent draws a card, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        PSYCHIC_POSSESSION,
        "Psychic Possession",
        "{2}{U}{U}",
        ControllerFilter::Opponent,
    )
    .with_ability(Ability::Static(StaticAbility::SkipStep {
        who: Who::You,
        step: Step::Draw,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Drew)
                    .with(EventPredicate::PlayerIs(PlayerRef::EnchantedPlayer)),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever enchanted opponent draws a card, you may draw a card."),
    )
}
