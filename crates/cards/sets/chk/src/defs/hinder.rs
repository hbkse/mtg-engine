use crate::ids::HINDER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CounteredDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Hinder: Counter target spell. If that spell is countered this way, put that card on your choice of the top or bottom of its owner's library instead of into that player's graveyard.
pub fn card() -> CardDefinition {
    let counter = |to| Effect::CounterInstead {
        target: 0,
        spells: ObjectFilter::spell(),
        to,
    };
    CardDefinition::instant(HINDER, "Hinder", "{1}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::ChoiceOf(vec![
            counter(CounteredDestination::TopOfLibrary),
            counter(CounteredDestination::BottomOfLibrary),
        ]),
    )
}
