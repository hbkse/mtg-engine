use crate::ids::CHANDRAS_INCINERATOR;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Chandra's Incinerator: This spell costs {X} less to cast, where X is the total amount of noncombat damage dealt to your opponents this turn.
// Trample
// Whenever a source you control deals noncombat damage to an opponent, this creature deals that much damage to target creature or planeswalker that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHANDRAS_INCINERATOR,
        "Chandra's Incinerator",
        "{5}{R}",
        &["Elemental"],
        6,
        6,
    )
    // Rule 118.7a.
    .with_ability(Ability::CostsLessBy(Amount::SumEvents {
        event: EventFilter::player_dealt_damage(Who::Opponent, Some(false)),
        window: Window::ThisTurn,
    }))
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::in_zone(FilterZone::Any).you_control(),
                Some(false),
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .any_type(&[CardType::Creature, CardType::Planeswalker])
                    .triggering_player_controls(),
            )],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever a source you control deals noncombat damage to an opponent, this creature deals that much damage to target creature or planeswalker that player controls."),
    )
}
