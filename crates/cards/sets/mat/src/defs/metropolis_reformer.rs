use crate::ids::METROPOLIS_REFORMER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Metropolis Reformer: Flying, vigilance
// You have hexproof.
// Whenever this creature is dealt damage, you gain that much life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        METROPOLIS_REFORMER,
        "Metropolis Reformer",
        "{2}{W}",
        &["Angel", "Cleric"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(Ability::Static(StaticAbility::you_have(Ability::Keyword(
        Keyword::Hexproof,
    ))))
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature is dealt damage, you gain that much life."),
    )
}
