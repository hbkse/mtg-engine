use crate::ids::ALMS_COLLECTOR;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Alms Collector: Flash. If an opponent would draw two or more cards, instead you and that player each draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALMS_COLLECTOR,
        "Alms Collector",
        "{3}{W}",
        &["Cat", "Cleric"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DrawsSeveral {
            who: Who::Opponent,
            at_least: 2,
        },
        instead: Instead::Effect(Box::new(Effect::seq(vec![
            Effect::draw(1),
            Effect::DrawCards {
                player: PlayerRef::ThatPlayer,
                count: Amount::Fixed(1),
            },
        ]))),
    }))
}
