use crate::ids::THOR_GUARDIAN_OF_MIDGARD;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Thor, Guardian of Midgard: Flying
// Whenever a source you control deals noncombat damage to an opponent, you may exile that many cards from the top of your library. You may play those cards this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOR_GUARDIAN_OF_MIDGARD,
        "Thor, Guardian of Midgard",
        "{3}{R}{R}",
        &["God", "Warrior", "Hero"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::in_zone(FilterZone::Any).you_control(),
                Some(false),
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::EventAmount),
                    })
                    .named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: false,
                        terms: Default::default(),
                    },
                ])),
            },
        )
        .with_text("Whenever a source you control deals noncombat damage to an opponent, you may exile that many cards from the top of your library. You may play those cards this turn."),
    )
}
