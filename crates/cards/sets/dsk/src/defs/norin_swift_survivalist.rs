use crate::helpers::*;
use crate::ids::NORIN_SWIFT_SURVIVALIST;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayUntil};
use mtg_engine_core::target::ObjectFilter;

// Norin, Swift Survivalist: Norin can't block.
// Whenever a creature you control becomes blocked, you may exile it. You may play that card from exile this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NORIN_SWIFT_SURVIVALIST,
        "Norin, Swift Survivalist",
        "{R}",
        &["Human", "Coward"],
        2,
        1,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        Ability::triggered(
            // Rule 509.3c: once, however many creatures block it.
            Trigger::BecomesBlocked {
                what: creatures_you_control(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::Triggering).named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: false,
                        terms: Default::default(),
                    },
                ])),
            },
        )
        .with_text("Whenever a creature you control becomes blocked, you may exile it. You may play that card from exile this turn."),
    )
}
