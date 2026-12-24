use crate::helpers::*;
use crate::ids::VERRAK_WARPED_SENGIR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};

// Verrak, Warped Sengir: Flying, deathtouch, lifelink
// Whenever you activate an ability that isn't a mana ability, if life was paid to activate it, you may pay that much life again. If you do, copy that ability. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VERRAK_WARPED_SENGIR, "Verrak, Warped Sengir", "{1}{W}{B}", &["Vampire"], 2, 2)
        .legendary()
        .with_keywords(&[Keyword::Flying, Keyword::Deathtouch, Keyword::Lifelink])
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::AbilityActivated)
                        .by(Who::You)
                        .with(EventPredicate::LifePaidToActivate),
                ),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Life { amount: Amount::LifePaidToActivate },
                    then: Some(Box::new(Effect::CopyAbility { target: Objects::TriggeringOther })),
                    otherwise: None,
                },
            )
            .with_text("Whenever you activate an ability that isn't a mana ability, if life was paid to activate it, you may pay that much life again. If you do, copy that ability. You may choose new targets for the copy."),
        )
}
