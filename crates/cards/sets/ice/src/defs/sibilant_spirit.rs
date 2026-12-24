use crate::ids::SIBILANT_SPIRIT;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Sibilant Spirit: Flying
// Whenever this creature attacks, defending player may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIBILANT_SPIRIT,
        "Sibilant Spirit",
        "{5}{U}",
        &["Spirit"],
        5,
        6,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self()),
            vec![],
            // The "may" is the defending player's choice.
            Effect::ChosenBy {
                chooser: PlayerRef::DefendingPlayer,
                effect: Box::new(Effect::Optional {
                    effect: Box::new(Effect::DrawCards {
                        player: PlayerRef::DefendingPlayer,
                        count: Amount::Fixed(1),
                    }),
                }),
            },
        )
        .with_text("Whenever this creature attacks, defending player may draw a card."),
    )
}
