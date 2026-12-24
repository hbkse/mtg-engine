use crate::ids::BREATHSTEALERS_CRYPT;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Breathstealer's Crypt: If a player would draw a card, instead they draw a card and reveal it. If it's a creature card, that player discards it unless they pay 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BREATHSTEALERS_CRYPT, "Breathstealer's Crypt", "{2}{U}{B}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Draw {
                who: Who::Any,
                condition: None,
                already_drawn: 0,
            },
            instead: Instead::Effect(Box::new(Effect::seq(vec![
                Effect::DrawAndReveal {
                    player: PlayerRef::ThatPlayer,
                }
                .named("drawn"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("drawn"),
                        filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
                    },
                    Effect::PayOrElse {
                        payer: PlayerRef::ThatPlayer,
                        cost: ResolutionCost::Life {
                            amount: Amount::Fixed(3),
                        },
                        then: None,
                        otherwise: Some(Box::new(Effect::DiscardObjects(Objects::named("drawn")))),
                    },
                ),
            ]))),
        }))
}
