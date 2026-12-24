use crate::helpers::*;
use crate::ids::GRAVE_VENERATIONS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Grave Venerations: When this enchantment enters, you become the monarch.
// At the beginning of your end step, if you're the monarch, return up to one target creature card from your graveyard to your hand.
// Whenever a creature you control dies, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GRAVE_VENERATIONS, "Grave Venerations", "{3}{B}")
        .with_ability(
            Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
                .with_text("When this enchantment enters, you become the monarch."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::You),
                Condition::you_are_the_monarch(),
                vec![TargetSpec::object(creature_card_in_your_graveyard()).optional()],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("At the beginning of your end step, if you're the monarch, return up to one target creature card from your graveyard to your hand."),
        )
        .with_ability(
            Ability::triggered(Trigger::dies(creatures_you_control()), vec![], drain(1)).with_text(
                "Whenever a creature you control dies, each opponent loses 1 life and you gain 1 life.",
            ),
        )
}
