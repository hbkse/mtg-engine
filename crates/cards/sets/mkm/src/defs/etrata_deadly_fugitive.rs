use crate::helpers::*;
use crate::ids::ETRATA_DEADLY_FUGITIVE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::ObjectFilter;

// Etrata, Deadly Fugitive: Deathtouch
// Face-down creatures you control have "{2}{U}{B}: Turn this creature face up. If you can't, exile it, then you may cast the exiled card without paying its mana cost."
// Whenever an Assassin you control deals combat damage to an opponent, cloak the top card of that player's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETRATA_DEADLY_FUGITIVE,
        "Etrata, Deadly Fugitive",
        "{1}{U}{B}",
        &["Vampire", "Assassin"],
        1,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature().face_down(true).you_control(),
        ability: Box::new(
            Ability::activated(
                vec![mana("{2}{U}{B}")],
                vec![],
                Effect::seq(vec![
                    Effect::TurnFaceUp(Objects::This),
                    // "If you can't": it wasn't turned face up (a cloaked
                    // instant or sorcery, or one that can't be, 708.8).
                    Effect::when(
                        Condition::Not(Box::new(Condition::Happened {
                            event: EventFilter::new(EventKind::TurnedFaceUp)
                                .object(ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any)),
                            window: Window::ThisResolution,
                        })),
                        Effect::seq(vec![
                            Effect::exile(Objects::This).named("exiled"),
                            Effect::CastIfAble {
less: 0,
                                what: Objects::named("exiled"),
                                player: PlayerRef::Controller,
                                free: true,
                                optional: true,
                                exiled_instead_of_graveyard: false,
                                cost: None,
                                any_mana: false,
                                transformed: false,
                                face_down: false,
                                spell_max_mana_value: None,
                                spells: None,
                            },
                        ]),
                    ),
                ]),
            )
            .with_text("{2}{U}{B}: Turn this creature face up. If you can't, exile it, then you may cast the exiled card without paying its mana cost."),
        ),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::permanent().subtype("Assassin").you_control(),
                Some(true),
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::cloak(Objects::TopOfLibrary {
                of: PlayerRef::Triggering,
                count: Box::new(Amount::Fixed(1)),
            }),
        )
        .with_text("Whenever an Assassin you control deals combat damage to an opponent, cloak the top card of that player's library."),
    )
}
