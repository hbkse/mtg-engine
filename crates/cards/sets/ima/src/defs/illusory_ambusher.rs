use crate::ids::ILLUSORY_AMBUSHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Illusory Ambusher: Flash (You may cast this spell any time you could cast an instant.)
// Whenever this creature is dealt damage, draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ILLUSORY_AMBUSHER,
        "Illusory Ambusher",
        "{4}{U}",
        &["Cat", "Illusion"],
        4,
        1,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature is dealt damage, draw that many cards."),
    )
}
