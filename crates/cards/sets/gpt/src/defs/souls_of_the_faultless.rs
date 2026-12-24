use crate::ids::SOULS_OF_THE_FAULTLESS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Souls of the Faultless: Defender (This creature can't attack.)
// Whenever this creature is dealt combat damage, you gain that much life and attacking player loses that much life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOULS_OF_THE_FAULTLESS,
        "Souls of the Faultless",
        "{W}{B}{B}",
        &["Spirit"],
        0,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::RecipientDealtDamage)
                    .object(ObjectFilter::attached_self())
                    .with(EventPredicate::Combat(true)),
            ),
            vec![],
            Effect::seq(vec![
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::EventAmount,
                },
                // The attacking player is the active player.
                Effect::LoseLife {
                    player: PlayerRef::ActivePlayer,
                    amount: Amount::EventAmount,
                },
            ]),
        )
        .with_text("Whenever this creature is dealt combat damage, you gain that much life and attacking player loses that much life."),
    )
}
