use crate::helpers::*;
use crate::ids::SORCERER_CLASS;
use mtg_engine_core::ability::Who;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::mana::{ManaRestriction, ManaType};

// Sorcerer Class: (Gain the next level as a sorcery to add its ability.)
// When this Class enters, draw two cards, then discard two cards.
// {U}{R}: Level 2
// Creatures you control have "{T}: Add {U} or {R}. Spend this mana only to cast an instant or sorcery spell or to gain a Class level."
// {3}{U}{R}: Level 3
// Whenever you cast an instant or sorcery spell, that spell deals damage to each opponent equal to the number of instant and sorcery spells you've cast this turn.
pub fn card() -> CardDefinition {
    // Rules 605.1a / 106.6 / 717.2a.
    let mana = Ability::Activated(ActivatedAbility {
        mana_ability: true,
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![],
            Effect::ProduceMana {
                mana: ManaProduce::Choice {
                    options: vec![ManaType::Blue, ManaType::Red],
                    count: 1,
                },
                restriction: Some(ManaRestriction {
                    spells: Some(instant_or_sorcery_spell()),
                    class_levels: true,
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        )
    });
    CardDefinition::class(SORCERER_CLASS, "Sorcerer Class", "{U}{R}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::draw(2),
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: Some(Amount::Fixed(2)),
                },
            ]))
            .with_text("When this Class enters, draw two cards, then discard two cards."),
        )
        .class_level(
            2,
            "{U}{R}",
            vec![Ability::Static(StaticAbility::GrantAbility {
                filter: creatures_you_control(),
                ability: Box::new(mana),
            })],
        )
        .class_level(
            3,
            "{3}{U}{R}",
            vec![
                Ability::triggered(
                    Trigger::you_cast(instant_or_sorcery_spell()),
                    vec![],
                    Effect::DealDamage {
                        from: Objects::Triggering,
                        to: DamageTo::Players(PlayerRef::EachOpponent),
                        amount: Amount::CountEvents {
                            event: EventFilter::cast(Who::You, instant_or_sorcery_spell()),
                            window: Window::ThisTurn,
                        },
                    },
                )
                .with_text("Whenever you cast an instant or sorcery spell, that spell deals damage to each opponent equal to the number of instant and sorcery spells you've cast this turn."),
            ],
        )
}
