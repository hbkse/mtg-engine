use crate::ids::FLEETING_MEMORIES;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Fleeting Memories: When this enchantment enters, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Whenever you sacrifice a Clue, target player mills three cards.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FLEETING_MEMORIES, "Fleeting Memories", "{2}{U}")
        .with_ability(
            Ability::when_enters(Effect::investigate())
                .with_text("When this enchantment enters, investigate."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::Sacrificed)
                        .by(Who::You)
                        .object(ObjectFilter::in_zone(FilterZone::Any).subtype("Clue")),
                ),
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(3),
                },
            )
            .with_text("Whenever you sacrifice a Clue, target player mills three cards."),
        )
}
