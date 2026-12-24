use crate::helpers::*;
use crate::ids::GANDALF_OF_THE_SECRET_FIRE;
use mtg_engine_core::Name;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Gandalf of the Secret Fire: Whenever you cast an instant or sorcery spell from your hand during an opponent's turn, exile that card with three time counters on it instead of putting it into your graveyard as it resolves. Then if the exiled card doesn't have suspend, it gains suspend. (At the beginning of your upkeep, remove a time counter. When the last is removed, you may play it without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GANDALF_OF_THE_SECRET_FIRE,
        "Gandalf of the Secret Fire",
        "{1}{U}{R}{W}",
        &["Avatar", "Wizard"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        // Rules 608.2n / 614.1a / 702.62a.
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::you_cast(
                    instant_or_sorcery_spell().cast_from_hand(),
                )),
                condition: Condition::Not(Box::new(Condition::YourTurn)),
            },
            vec![],
            Effect::ExileAsItResolves {
optional: false,
                spells: Objects::Triggering,
                counters: vec![(CounterKind::time(), 3)],
                plotted: false,
                if_you_do: Some(Box::new(Effect::gain_suspend(Objects::Called(Name::EXILED)))),
            },
        )
        .with_text("Whenever you cast an instant or sorcery spell from your hand during an opponent's turn, exile that card with three time counters on it instead of putting it into your graveyard as it resolves. Then if the exiled card doesn't have suspend, it gains suspend."),
    )
}
