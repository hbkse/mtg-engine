use crate::ids::DELUSIONS_OF_MEDIOCRITY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Delusions of Mediocrity: When this enchantment enters, you gain 10 life.
// When this enchantment leaves the battlefield, you lose 10 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DELUSIONS_OF_MEDIOCRITY, "Delusions of Mediocrity", "{3}{U}")
        .with_ability(
            Ability::when_enters(Effect::gain_life(10))
                .with_text("When this enchantment enters, you gain 10 life."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(10),
                },
            )
            .with_text("When this enchantment leaves the battlefield, you lose 10 life."),
        )
}
