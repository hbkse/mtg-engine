use crate::ids::SONG_OF_CREATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Song of Creation: You may play an additional land on each of your turns.
// Whenever you cast a spell, draw two cards.
// At the beginning of your end step, discard your hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SONG_OF_CREATION, "Song of Creation", "{1}{G}{U}{R}")
        .with_ability(Ability::Static(StaticAbility::AdditionalLand))
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell()),
                vec![],
                Effect::draw(2),
            )
            .with_text("Whenever you cast a spell, draw two cards."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                },
            )
            .with_text("At the beginning of your end step, discard your hand."),
        )
}
