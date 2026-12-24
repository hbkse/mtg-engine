use crate::ids::BATTLEWING_MYSTIC;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};

// Battlewing Mystic: Kicker {R} (You may pay an additional {R} as you cast this spell.)
// Flying
// When this creature enters, if it was kicked, discard your hand, then draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTLEWING_MYSTIC,
        "Battlewing Mystic",
        "{1}{U}",
        &["Bird", "Wizard"],
        2,
        1,
    )
    .with_ability(Ability::kicker("{R}"))
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                },
                Effect::draw(2),
            ]),
        )
        .with_text(
            "When this creature enters, if it was kicked, discard your hand, then draw two cards.",
        ),
    )
}
