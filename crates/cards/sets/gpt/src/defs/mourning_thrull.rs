use crate::ids::MOURNING_THRULL;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Mourning Thrull: ({W/B} can be paid with either {W} or {B}.)
// Flying
// Whenever this creature deals damage, you gain that much life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOURNING_THRULL,
        "Mourning Thrull",
        "{1}{W/B}",
        &["Thrull"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // Once for all the damage it deals at the same time (603.2c).
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Anything,
            ),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature deals damage, you gain that much life."),
    )
}
