use crate::ids::HYPERGENESIS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Hypergenesis: Suspend 3—{1}{G}{G}
// Starting with you, each player may put an artifact, creature, enchantment, or land card from their hand onto the battlefield. Repeat this process until no one puts a card onto the battlefield.
pub fn card() -> CardDefinition {
    // No mana cost (rules 202.1b, 118.6): only cast through suspend.
    CardDefinition::sorcery(HYPERGENESIS, "Hypergenesis", "")
        .with_color_indicator(&[Color::Green])
        .spell(
            vec![],
            // Rule 608.2c: rounds, starting with you, while someone puts a card.
            Effect::RepeatWhile {
                effect: Box::new(Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayerStartingWithYou,
                    effect: Box::new(Effect::seq(vec![
                        Effect::ChooseObjects {
                            chooser: PlayerRef::ThatPlayer,
                            filter: ObjectFilter::card_in_hand()
                                .owned_by(ControllerFilter::ThatPlayer)
                                .with_type(CardType::Artifact)
                                .with_type(CardType::Creature)
                                .with_type(CardType::Enchantment)
                                .with_type(CardType::Land),
                            count: Amount::Fixed(1),
                            add_to_chosen: false,
                            per_type: false,
                            up_to: true,
                            together: vec![],
                        }
                        .named("chosen"),
                        Effect::PutOntoBattlefield {
                            what: Objects::named("chosen"),
                            owner_controls: false,
                            under: Some(PlayerRef::ThatPlayer),
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        },
                    ])),
                }),
                condition: Condition::Happened {
                    event: EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Hand)
                        .to(FilterZone::Battlefield),
                    window: Window::ThisProcess,
                },
            },
        )
        .suspend(3, "{1}{G}{G}")
}
