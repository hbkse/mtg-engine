use crate::ids::JESKA_THRICE_REBORN;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Jeska, Thrice Reborn: Jeska enters with a loyalty counter on her for each time you've cast a commander from the command zone this game.
// 0: Choose target creature. Until your next turn, if that creature would deal combat damage to one of your opponents, it deals triple that damage to that player instead.
// −X: Jeska deals X damage to each of up to three targets.
// Jeska, Thrice Reborn can be your commander.
// Partner
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        JESKA_THRICE_REBORN,
        "Jeska, Thrice Reborn",
        "{2}{R}",
        "Jeska",
        0,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::Loyalty,
        count: Amount::CountEvents {
            event: EventFilter::cast(Who::You, ObjectFilter::spell().commander())
                .from(FilterZone::Command),
            window: Window::ThisGame,
        },
        condition: None,
    }))
    .with_ability(
        Ability::loyalty(
            0,
            vec![TargetSpec::creature()],
            // Rule 614.1a. Two of these multiply the damage by nine.
            Effect::UntilYourNextTurn(Box::new(Effect::rule_about(Objects::Target(0), |it| {
                StaticAbility::Replace {
                    event: ProposedEvent::DamageDealt {
                        source: it,
                        opponents_only: false,
                        to_player: Some(Who::Opponent),
                        combat: Some(true),
                        to: None,
                    },
                    instead: Instead::Triple,
                }
            }))),
        )
        .with_text("0: Choose target creature. Until your next turn, if that creature would deal combat damage to one of your opponents, it deals triple that damage to that player instead."),
    )
    .with_ability(
        Ability::loyalty_minus_x(
            vec![TargetSpec::any_target().up_to(Amount::Fixed(3))],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::X,
            },
        )
        .with_text("−X: Jeska deals X damage to each of up to three targets."),
    )
    .with_keywords(&[Keyword::Partner])
}
