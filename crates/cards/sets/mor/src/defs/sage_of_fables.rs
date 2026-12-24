use crate::helpers::*;
use crate::ids::SAGE_OF_FABLES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Sage of Fables: Each other Wizard creature you control enters with an additional +1/+1 counter on it.
// {2}, Remove a +1/+1 counter from a creature you control: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAGE_OF_FABLES,
        "Sage of Fables",
        "{2}{U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::creature()
            .subtype("Wizard")
            .you_control()
            .other(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::remove_counters_from(creatures_you_control(), CounterKind::PlusOnePlusOne, 1),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}, Remove a +1/+1 counter from a creature you control: Draw a card."),
    )
}
