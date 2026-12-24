use crate::helpers::*;
use crate::ids::EDGAR_ANCIENT_BLOODLORD;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Edgar, Ancient Bloodlord: Whenever another creature or planeswalker you control dies, you gain 1 life. {2}, Sacrifice another creature or planeswalker: Put a +1/+1 counter on Edgar. He gains menace until end of turn. (He can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EDGAR_ANCIENT_BLOODLORD,
        "Edgar, Ancient Bloodlord",
        "{W}{B}",
        &["Vampire", "Noble"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::creature()
                    .with_type(CardType::Planeswalker)
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever another creature or planeswalker you control dies, you gain 1 life."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::SacrificeMatching(
                    ObjectFilter::creature()
                        .with_type(CardType::Planeswalker)
                        .you_control()
                        .other(),
                ),
            ],
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(1),
                Effect::gain_keyword(Objects::This, Menace),
            ]),
        )
        .with_text("{2}, Sacrifice another creature or planeswalker: Put a +1/+1 counter on Edgar. He gains menace until end of turn."),
    )
}
