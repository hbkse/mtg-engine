use crate::ids::DUNGEON_CRAWLER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Dungeon Crawler: This creature enters tapped.
// Whenever you complete a dungeon, you may return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DUNGEON_CRAWLER, "Dungeon Crawler", "{B}", &["Zombie"], 2, 1)
        .with_ability(Ability::enters_tapped())
        // Rules 309.7, 113.6k.
        .with_ability(
            Ability::triggered_from_graveyard(
                Trigger::completes_dungeon(Who::You),
                None,
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::ReturnToHand(Objects::This)),
                },
            )
            .with_text("Whenever you complete a dungeon, you may return this card from your graveyard to your hand."),
        )
}
