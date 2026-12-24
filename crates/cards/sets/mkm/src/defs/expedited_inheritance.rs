use crate::ids::EXPEDITED_INHERITANCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Expedited Inheritance: Whenever a creature is dealt damage, its controller may exile that many cards from the top of their library. They may play those cards until the end of their next turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(EXPEDITED_INHERITANCE, "Expedited Inheritance", "{R}{R}")
        .with_ability(
            // Rule 603.2c: once for all the damage dealt to it at the same
            // time.
            Ability::triggered(
                Trigger::dealt_damage(ObjectFilter::creature()),
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::ControllerOf(That::Triggering),
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::exile(Objects::TopOfLibrary {
                                of: PlayerRef::ThatPlayer,
                                count: Box::new(Amount::EventAmount),
                            }).named("exiled"),
                            Effect::MayPlay {
                                what: Objects::named("exiled"),
                                choose: None,
                                until: PlayUntil::EndOfYourNextTurn,
                                free: false,
                                cast_only: false,
                                terms: PlayTerms {
                                    player: Some(PlayerRef::ThatPlayer),
                                    ..Default::default()
                                },
                            },
                        ])),
                    }),
                },
            )
            .with_text("Whenever a creature is dealt damage, its controller may exile that many cards from the top of their library. They may play those cards until the end of their next turn."),
        )
}
