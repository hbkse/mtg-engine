use crate::helpers::*;
use crate::ids::ARAGORN_AND_ARWEN_WED;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Aragorn and Arwen, Wed: Vigilance
// Whenever Aragorn and Arwen enters or attacks, put a +1/+1 counter on each other creature you control. You gain 1 life for each other creature you control.
pub fn card() -> CardDefinition {
    let others = || creatures_you_control().other();
    CardDefinition::creature(ARAGORN_AND_ARWEN_WED, "Aragorn and Arwen, Wed", "{4}{G}{W}", &["Human", "Elf", "Noble"], 3, 6)
        .legendary()
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![],
                Effect::seq(vec![
                    plus_counter(Objects::Matching(others())),
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: count(others()),
                    },
                ]),
            )
            .with_text("Whenever Aragorn and Arwen enters or attacks, put a +1/+1 counter on each other creature you control. You gain 1 life for each other creature you control."),
        )
}
