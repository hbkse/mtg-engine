use crate::ids::OBSTINATE_BALOTH;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Obstinate Baloth: When this creature enters, you gain 4 life.
// If a spell or ability an opponent controls causes you to discard this card, put it onto the battlefield instead of putting it into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OBSTINATE_BALOTH,
        "Obstinate Baloth",
        "{2}{G}{G}",
        &["Beast"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(4))
            .with_text("When this creature enters, you gain 4 life."),
    )
    // Rule 614.1a: a replacement effect that works from the hand.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Discarded {
            what: ObjectFilter::attached_self(),
            by_opponent: true,
        },
        instead: Instead::PutOntoBattlefield,
    }))
}
