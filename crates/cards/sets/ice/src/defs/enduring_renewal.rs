use crate::ids::ENDURING_RENEWAL;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Enduring Renewal: Play with your hand revealed.
// If you would draw a card, reveal the top card of your library instead. If it's a creature card, put it into your graveyard. Otherwise, draw a card.
// Whenever a creature is put into your graveyard from the battlefield, return it to your hand.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::enchantment(ENDURING_RENEWAL, "Enduring Renewal", "{2}{W}{W}")
        .with_ability(Ability::Static(StaticAbility::PlayWithHandRevealed))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Draw {
                who: Who::You,
                condition: None,
                already_drawn: 0,
            },
            instead: Instead::Effect(Box::new(Effect::seq(vec![
                Effect::Reveal(top()),
                Effect::if_else(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    },
                    Effect::PutIntoGraveyard(top()),
                    Effect::draw(1),
                ),
            ]))),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().you_own()),
                vec![],
                Effect::ReturnToHand(Objects::Triggering),
            )
            .with_text("Whenever a creature is put into your graveyard from the battlefield, return it to your hand."),
        )
}
