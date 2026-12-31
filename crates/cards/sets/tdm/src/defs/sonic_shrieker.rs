use crate::helpers::*;
use crate::ids::SONIC_SHRIEKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sonic Shrieker: Flying
// When this creature enters, it deals 2 damage to any target and you gain 2 life. If a player is dealt damage this way, they discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SONIC_SHRIEKER,
        "Sonic Shrieker",
        "{2}{R}{W}{B}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                Effect::damage(2, 0),
                Effect::gain_life(2),
                // Rule 608.2c: only a player dealt damage by this
                // resolution discards.
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::when(
                        Condition::Happened {
                            event: EventFilter::new(EventKind::DamageDealt)
                                .source(ObjectFilter::attached_self()).with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                            window: Window::ThisResolution,
                        },
                        discard_for(1, PlayerRef::ThatPlayer),
                    )),
                },
            ]),
        )
        .with_text("When this creature enters, it deals 2 damage to any target and you gain 2 life. If a player is dealt damage this way, they discard a card."),
    )
}
