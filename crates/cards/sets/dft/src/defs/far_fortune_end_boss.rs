use crate::helpers::*;
use crate::ids::FAR_FORTUNE_END_BOSS;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Far Fortune, End Boss: Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// Whenever you attack, Far Fortune deals 1 damage to each opponent.
// Max speed — If a source you control would deal damage to an opponent or a permanent an opponent controls, it deals that much damage plus 1 instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAR_FORTUNE_END_BOSS,
        "Far Fortune, End Boss",
        "{2}{B}{R}",
        &["Human", "Mercenary"],
        4,
        5,
    )
    .legendary()
    .with_ability(Ability::start_your_engines())
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            damage_each_opponent(1),
        )
        .with_text("Whenever you attack, Far Fortune deals 1 damage to each opponent."),
    )
    .with_ability(Ability::max_speed(Ability::Static(
        StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                source: ObjectFilter::in_zone(FilterZone::Any).you_control(),
                opponents_only: true,
                to_player: None,
                combat: None,
                to: None,
            },
            instead: Instead::Plus(Amount::Fixed(1)),
        },
    )))
}
