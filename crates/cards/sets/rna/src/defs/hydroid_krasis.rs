use crate::ids::HYDROID_KRASIS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Hydroid Krasis: When you cast this spell, you gain half X life and draw half X cards. Round down each time.
// Flying, trample
// This creature enters with X +1/+1 counters on it.
pub fn card() -> CardDefinition {
    let half_x = || Amount::Half {
        of: Box::new(Amount::Quantity {
            of: Objects::Triggering,
            what: Quantity::ValueOfX,
        }),
        round_up: false,
    };
    CardDefinition::creature(
        HYDROID_KRASIS,
        "Hydroid Krasis",
        "{X}{G}{U}",
        &["Jellyfish", "Hydra", "Beast"],
        0,
        0,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::seq(vec![
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: half_x(),
                },
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: half_x(),
                },
            ]),
        )
        .with_text("When you cast this spell, you gain half X life and draw half X cards. Round down each time."),
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
}
