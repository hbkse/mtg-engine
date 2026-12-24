use crate::helpers::*;
use crate::ids::NAJAL_THE_STORM_RUNNER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Najal, the Storm Runner: You may cast sorcery spells as though they had flash.
// Whenever Najal attacks, you may pay {2}. If you do, when you next cast an instant or sorcery spell this turn, copy it. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NAJAL_THE_STORM_RUNNER,
        "Najal, the Storm Runner",
        "{2}{U}{U}{R}",
        &["Efreet", "Wizard"],
        5,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
        spells: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Sorcery),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                // Rule 603.7a: a delayed triggered ability; 707.10c: the
                // copy may get new targets.
                then: Some(Box::new(Effect::Delayed {
                    at: DelayedAt::YouNextCast(instant_or_sorcery_spell()),
                    effect: Box::new(Effect::copy_spell(Objects::Triggering)),
                    targets: vec![],
                    this_turn: true,
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever Najal attacks, you may pay {2}. If you do, when you next cast an instant or sorcery spell this turn, copy it. You may choose new targets for the copy."),
    )
}
