use crate::ids::BELBE_CORRUPTED_OBSERVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::turn::Step;

// Belbe, Corrupted Observer: At the beginning of each postcombat main phase, the active player adds {C}{C} for each of your opponents who lost life this turn. (Damage causes loss of life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BELBE_CORRUPTED_OBSERVER, "Belbe, Corrupted Observer", "{B}{G}", &["Phyrexian", "Zombie", "Elf"], 2, 2)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::PostcombatMain, Who::Any),
            vec![],
            // Two players: you have one opponent, who lost life or didn't.
            Effect::when(
                Condition::opponent_lost_life_this_turn(),
                Effect::ForEachPlayer {
                    players: PlayerRef::ActivePlayer,
                    effect: Box::new(Effect::produce(ManaProduce::Fixed(vec![
                        ManaType::Colorless,
                        ManaType::Colorless,
                    ]))),
                },
            ),
        )
        .with_text("At the beginning of each postcombat main phase, the active player adds {C}{C} for each of your opponents who lost life this turn."),
    )
}
