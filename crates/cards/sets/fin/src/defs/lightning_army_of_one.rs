use crate::ids::LIGHTNING_ARMY_OF_ONE;
use mtg_engine_core::ability::{
    Ability, Instead, Keyword::*, ProposedEvent, StaticAbility, Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Lightning, Army of One: First strike, trample, lifelink
// Stagger — Whenever Lightning deals combat damage to a player, until your next turn, if a source would deal damage to that player or a permanent that player controls, it deals double that damage instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIGHTNING_ARMY_OF_ONE,
        "Lightning, Army of One",
        "{1}{R}{W}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[FirstStrike, Trample, Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            // Rule 614.1a: a doubling replacement for the damaged player
            // (an opponent, with two players) and their permanents, lasting
            // until your next turn (500.4).
            Effect::UntilYourNextTurn(Box::new(Effect::grant_player_abilities(vec![
                Ability::Static(StaticAbility::Replace {
                    event: ProposedEvent::DamageDealt {
                        source: ObjectFilter::in_zone(FilterZone::Any),
                        opponents_only: true,
                        to_player: None,
                        combat: None,
                        to: None,
                    },
                    instead: Instead::Double,
                }),
            ]))),
        )
        .with_text("Stagger — Whenever Lightning deals combat damage to a player, until your next turn, if a source would deal damage to that player or a permanent that player controls, it deals double that damage instead."),
    )
}
