use crate::ids::KJELDORAN_GARGOYLE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Kjeldoran Gargoyle: Flying, first strike
// Whenever this creature deals damage, you gain that much life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KJELDORAN_GARGOYLE,
        "Kjeldoran Gargoyle",
        "{5}{W}",
        &["Gargoyle"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once, on all the damage it deals at the same time.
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
