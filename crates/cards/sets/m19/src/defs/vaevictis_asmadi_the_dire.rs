use crate::ids::VAEVICTIS_ASMADI_THE_DIRE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vaevictis Asmadi, the Dire: Flying
// Whenever Vaevictis Asmadi attacks, for each player, choose target permanent that player controls. Those players sacrifice those permanents. Each player who sacrificed a permanent this way reveals the top card of their library, then puts it onto the battlefield if it's a permanent card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAEVICTIS_ASMADI_THE_DIRE,
        "Vaevictis Asmadi, the Dire",
        "{3}{B}{R}{G}",
        &["Elder", "Dragon"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // Rules 115.1 / 601.2c: one target for each player (two players:
        // you and your opponent), each a separate choice; if a player
        // controls no permanent the ability has no legal targets (603.3d).
        Ability::triggered(
            Trigger::this_attacks(),
            vec![
                TargetSpec::permanent().you_control(),
                TargetSpec::permanent().opponent_controls().separate_word(),
            ],
            Effect::seq(vec![
                Effect::sacrifice_by(Objects::EachTarget, PlayerRef::EachPlayer),
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::when(
                        Condition::Happened {
                            event: EventFilter::new(EventKind::Sacrificed)
                                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                            window: Window::ThisResolution,
                        },
                        Effect::Reveal(Objects::TopOfLibrary {
                            of: PlayerRef::ThatPlayer,
                            count: Box::new(Amount::Fixed(1)),
                        })
                        .joining("revealed"),
                    )),
                },
                // The permanent cards among them (110.4a) enter at the same
                // time, each under its owner's control (608.2e).
                Effect::PutOntoBattlefield {
                    what: Objects::Matching(
                        ObjectFilter::card_in_library()
                            .among(Objects::named("revealed"))
                            .any_type(&CardType::PERMANENT_TYPES),
                    ),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ]),
        )
        .with_text("Whenever Vaevictis Asmadi attacks, for each player, choose target permanent that player controls. Those players sacrifice those permanents. Each player who sacrificed a permanent this way reveals the top card of their library, then puts it onto the battlefield if it's a permanent card."),
    )
}
