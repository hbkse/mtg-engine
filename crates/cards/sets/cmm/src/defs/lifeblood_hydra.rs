use crate::ids::LIFEBLOOD_HYDRA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Lifeblood Hydra: Trample
// This creature enters with X +1/+1 counters on it.
// When this creature dies, you gain life and draw cards equal to its power.
pub fn card() -> CardDefinition {
    // Rule 603.10a: its power as it last existed on the battlefield.
    let power = || Amount::Quantity {
        of: Objects::Triggering,
        what: Quantity::Power,
    };
    CardDefinition::creature(
        LIFEBLOOD_HYDRA,
        "Lifeblood Hydra",
        "{X}{G}{G}{G}",
        &["Hydra"],
        0,
        0,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
    .with_ability(
        Ability::when_dies(Effect::seq(vec![
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: power(),
            },
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: power(),
            },
        ]))
        .with_text("When this creature dies, you gain life and draw cards equal to its power."),
    )
}
