use crate::helpers::*;
use crate::ids::WITCHSTALKER;
use mtg_engine_core::ability::{Ability, Keyword::Hexproof, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Witchstalker: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
// Whenever an opponent casts a blue or black spell during your turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WITCHSTALKER, "Witchstalker", "{1}{G}{G}", &["Wolf"], 3, 3)
        .with_keywords(&[Hexproof])
        .with_ability(
            Ability::triggered(
                Trigger::While {
                    trigger: Box::new(Trigger::casts(
                        Who::Opponent,
                        ObjectFilter::spell().color(Color::Blue).color(Color::Black),
                    )),
                    condition: Condition::YourTurn,
                },
                vec![],
                plus_one_counter(Objects::This),
            )
            .with_text("Whenever an opponent casts a blue or black spell during your turn, put a +1/+1 counter on this creature."),
        )
}
