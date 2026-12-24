use crate::ids::SCREAMING_NEMESIS;
use mtg_engine_core::ability::{Ability, Keyword::Haste, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, DamageTo, Effect, ForAsLongAs, Objects, PlayerRef,
};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Screaming Nemesis: Haste
// Whenever this creature is dealt damage, it deals that much damage to any other target. If a player is dealt damage this way, they can't gain life for the rest of the game.
pub fn card() -> CardDefinition {
    // Rule 120.3: the player target was dealt damage by this resolution.
    let player_dealt_damage = Condition::Happened {
        event: EventFilter::new(EventKind::DamageDealt)
            .with(EventPredicate::PlayerIs(PlayerRef::Target(0))),
        window: Window::ThisResolution,
    };
    CardDefinition::creature(
        SCREAMING_NEMESIS,
        "Screaming Nemesis",
        "{2}{R}",
        &["Spirit"],
        3,
        3,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![TargetSpec::any_other_target(ObjectFilter::attached_self())],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::EventAmount,
                },
                // Rules 119.7 / 611.2a.
                Effect::when(
                    player_dealt_damage,
                    Effect::ForAsLongAs {
                        condition: ForAsLongAs::TheRestOfTheGame,
                        effect: Box::new(Effect::player_gets(
                            PlayerRef::Target(0),
                            StaticAbility::cant_gain_life(Who::You),
                        )),
                    },
                ),
            ]),
        )
        .with_text("Whenever this creature is dealt damage, it deals that much damage to any other target. If a player is dealt damage this way, they can't gain life for the rest of the game."),
    )
}
