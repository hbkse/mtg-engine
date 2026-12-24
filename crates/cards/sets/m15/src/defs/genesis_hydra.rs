use crate::helpers::*;
use crate::ids::GENESIS_HYDRA;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Genesis Hydra: When you cast this spell, reveal the top X cards of your library. You may put a nonland permanent card with mana value X or less from among them onto the battlefield. Then shuffle the rest into your library.
// This creature enters with X +1/+1 counters on it.
pub fn card() -> CardDefinition {
    let x = || Amount::Quantity {
        of: Objects::Triggering,
        what: Quantity::ValueOfX,
    };
    CardDefinition::creature(
        GENESIS_HYDRA,
        "Genesis Hydra",
        "{X}{G}{G}",
        &["Plant", "Hydra"],
        0,
        0,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(x()),
                }),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(x()),
                    filter: permanent_card(FilterZone::Library)
                        .not_type(Land)
                        .max_mana_value_amount(x()),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
            ]),
        )
        .with_text("When you cast this spell, reveal the top X cards of your library. You may put a nonland permanent card with mana value X or less from among them onto the battlefield. Then shuffle the rest into your library."),
    )
    // Rule 614.1c.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
}
