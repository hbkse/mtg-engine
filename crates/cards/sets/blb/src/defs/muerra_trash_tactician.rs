use crate::helpers::*;
use crate::ids::MUERRA_TRASH_TACTICIAN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, ManaProduce, Objects, PlayUntil};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Muerra, Trash Tactician: At the beginning of your first main phase, add {R} or {G} for each Raccoon you control.
// Whenever you expend 4, you gain 3 life. (You expend 4 as you spend your fourth total mana to cast spells during a turn.)
// Whenever you expend 8, exile the top two cards of your library. Until the end of your next turn, you may play those cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MUERRA_TRASH_TACTICIAN,
        "Muerra, Trash Tactician",
        "{1}{R}{G}",
        &["Raccoon", "Warrior"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            vec![],
            // Each mana is {R} or {G} as its own choice (106.1a).
            Effect::produce(ManaProduce::any_combination_of(
                Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::permanent().you_control().subtype("Raccoon")),
                    what: Aggregate::Count,
                },
                vec![ManaType::Red, ManaType::Green],
            )),
        )
        .with_text("At the beginning of your first main phase, add {R} or {G} for each Raccoon you control."),
    )
    .with_ability(
        Ability::triggered(Trigger::expend(Who::You, 4), vec![], Effect::gain_life(3))
            .with_text("Whenever you expend 4, you gain 3 life."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::expend(Who::You, 8),
            vec![],
            may_play_top(2, None, PlayUntil::EndOfYourNextTurn),
        )
        .with_text("Whenever you expend 8, exile the top two cards of your library. Until the end of your next turn, you may play those cards."),
    )
}
