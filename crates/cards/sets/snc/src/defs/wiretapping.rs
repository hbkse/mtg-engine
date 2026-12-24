use crate::helpers::*;
use crate::ids::WIRETAPPING;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};
use mtg_engine_core::turn::Step;

// Wiretapping: Hideaway 5 (When this enchantment enters, look at the top five cards of your library, exile one face down, then put the rest on the bottom in a random order.)
// Whenever you draw your first card during each of your draw steps, draw a card. Then if you have nine or more cards in hand, you may play the exiled card without paying its mana cost.
pub fn card() -> CardDefinition {
    let exiled = || Objects::ExiledWithThis;
    CardDefinition::enchantment(WIRETAPPING, "Wiretapping", "{4}{U}")
        .with_ability(Ability::hideaway(5))
        .with_ability(
            Ability::triggered(
                // The first card drawn in your draw step: it's your draw step
                // and this is the only card drawn in it so far.
                Trigger::While {
                    trigger: Box::new(Trigger::draws(Who::You, None)),
                    condition: Condition::All(vec![
                        Condition::YourTurn,
                        Condition::DuringStep(Step::Draw),
                        Condition::AmountEquals {
                            amount: Amount::CountEvents {
                                event: EventFilter::drew(Who::You),
                                window: Window::ThisStep,
                            },
                            n: 1,
                        },
                    ]),
                },
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: count(ObjectFilter::card_in_hand().you_control()),
                            n: 9,
                        },
                        // Rules 406.3a / 305.9: a land is played, anything
                        // else cast.
                        Effect::if_else(
                            Condition::Matches {
                                what: exiled(),
                                filter: ObjectFilter::in_zone(FilterZone::Exile)
                                    .with(Predicate::TypeFaceUp(vec![CardType::Land])),
                            },
                            Effect::Optional {
                                effect: Box::new(Effect::PlayLand(exiled())),
                            },
                            Effect::CastIfAble {
less: 0,
                                any_mana: false,
                                transformed: false,
                                face_down: false,
                                spell_max_mana_value: None,
                                spells: None,
                                what: exiled(),
                                player: PlayerRef::Controller,
                                free: true,
                                optional: true,
                                exiled_instead_of_graveyard: false,
                                cost: None,
                            },
                        ),
                    ),
                ]),
            )
            .with_text("Whenever you draw your first card during each of your draw steps, draw a card. Then if you have nine or more cards in hand, you may play the exiled card without paying its mana cost."),
        )
}
