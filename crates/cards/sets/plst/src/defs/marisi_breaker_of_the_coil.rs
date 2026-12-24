use crate::helpers::{creatures_you_control, self_static};
use crate::ids::MARISI_BREAKER_OF_THE_COIL;
use mtg_engine_core::ability::{Ability, DamageRecipient, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Marisi, Breaker of the Coil: Your opponents can't cast spells during combat.
// Whenever a creature you control deals combat damage to a player, goad each creature that player controls. (Until your next turn, those creatures attack each combat if able and attack a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARISI_BREAKER_OF_THE_COIL,
        "Marisi, Breaker of the Coil",
        "{1}{R}{G}{W}",
        &["Cat", "Warrior"],
        5,
        4,
    )
    .legendary()
    .with_ability(self_static(
        Condition::DuringCombat {
            before_blockers: false,
        },
        StaticAbility::CantCast {
            spells: ObjectFilter::spell(),
            casters: Who::Opponent,
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::goad(Objects::Matching(
                ObjectFilter::creature().triggering_player_controls(),
            )),
        )
        .with_text("Whenever a creature you control deals combat damage to a player, goad each creature that player controls."),
    )
}
