use crate::helpers::*;
use crate::ids::KAI_WINN_FAITHLESS_LEADER;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Kai Winn, Faithless Leader: As Kai Winn enters, choose a nonland card name.
// Whenever an opponent casts a spell with the chosen name or activates an ability of a source with the chosen name, that player loses 3 life.
pub fn card() -> CardDefinition {
    let text = "Whenever an opponent casts a spell with the chosen name or activates an ability of a source with the chosen name, that player loses 3 life.";
    CardDefinition::creature(
        KAI_WINN_FAITHLESS_LEADER,
        "Kai Winn, Faithless Leader",
        "{1}{B}",
        &["Bajoran", "Cleric"],
        3,
        1,
    )
    .legendary()
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::NonlandCardName))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell().chosen_name()),
            vec![],
            lose(3, mtg_engine_core::effect::PlayerRef::Triggering),
        )
        .with_text(text),
    )
    // Mana abilities count too.
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::Opponent)
                    .with(EventPredicate::IncludingManaAbilities)
                    .with(EventPredicate::Source(
                        ObjectFilter::in_zone(FilterZone::Any).chosen_name(),
                    )),
            ),
            vec![],
            lose(3, mtg_engine_core::effect::PlayerRef::Triggering),
        )
        .with_text(text),
    )
}
