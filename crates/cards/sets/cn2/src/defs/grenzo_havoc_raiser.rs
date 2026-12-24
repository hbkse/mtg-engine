use crate::helpers::*;
use crate::ids::GRENZO_HAVOC_RAISER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grenzo, Havoc Raiser: Whenever a creature you control deals combat damage to a player, choose one —
// • Goad target creature that player controls.
// • Exile the top card of that player's library. Until end of turn, you may cast that card and you may spend mana as though it were mana of any color to cast that spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRENZO_HAVOC_RAISER,
        "Grenzo, Havoc Raiser",
        "{R}{R}",
        &["Goblin", "Rogue"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal(
            Trigger::deals_damage(
                creatures_you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            None,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::creature().triggering_player_controls(),
                    )],
                    Effect::goad(Objects::Target(0)),
                ),
                (
                    vec![],
                    Effect::seq(vec![
                        Effect::exile(Objects::TopOfLibrary {
                            of: PlayerRef::Triggering,
                            count: Box::new(Amount::Fixed(1)),
                        })
                        .named("exiled"),
                        Effect::MayPlay {
                            what: Objects::named("exiled"),
                            choose: None,
                            until: PlayUntil::EndOfTurn,
                            free: false,
                            cast_only: true,
                            terms: PlayTerms {
                                any_color: true,
                                ..Default::default()
                            },
                        },
                    ]),
                ),
            ],
            false,
        )
        .with_text("Whenever a creature you control deals combat damage to a player, choose one —\n• Goad target creature that player controls.\n• Exile the top card of that player's library. Until end of turn, you may cast that card and you may spend mana as though it were mana of any color to cast that spell."),
    )
}
