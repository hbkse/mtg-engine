use crate::helpers::*;
use crate::ids::ZURI_WARRIOR_OF_WAKANDA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Zuri, Warrior of Wakanda: Trample
// Whenever you cast an artifact spell with mana value 4 or greater, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZURI_WARRIOR_OF_WAKANDA, "Zuri, Warrior of Wakanda", "{1}{G}", &["Human", "Warrior", "Hero"], 2, 2)
        .legendary()
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(
                    ObjectFilter::spell()
                        .with_type(CardType::Artifact)
                        .min_mana_value(4),
                ),
                vec![],
                plus_counter(Objects::Matching(creatures_you_control())),
            )
            .with_text("Whenever you cast an artifact spell with mana value 4 or greater, put a +1/+1 counter on each creature you control."),
        )
}
