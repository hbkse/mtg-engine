use crate::helpers::*;
use crate::ids::BONTUS_MONUMENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Bontu's Monument: Black creature spells you cast cost {1} less to cast.
// Whenever you cast a creature spell, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BONTUS_MONUMENT, "Bontu's Monument", "{3}").legendary()
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().with_type(CardType::Creature).color(Color::Black),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().with_type(CardType::Creature)),
            vec![],
            drain(1),
        )
        .with_text("Whenever you cast a creature spell, each opponent loses 1 life and you gain 1 life."),
    )
}
