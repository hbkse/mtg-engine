use crate::helpers::*;
use crate::ids::DEMONIC_LORE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Demonic Lore: When this enchantment enters, draw three cards.
// At the beginning of your end step, you lose 2 life for each card in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DEMONIC_LORE, "Demonic Lore", "{2}{B}")
        .with_ability(
            Ability::when_enters(Effect::draw(3))
                .with_text("When this enchantment enters, draw three cards."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Scaled(
                        Box::new(count(ObjectFilter::card_in_hand().you_own())),
                        2,
                    ),
                },
            )
            .with_text(
                "At the beginning of your end step, you lose 2 life for each card in your hand.",
            ),
        )
}
