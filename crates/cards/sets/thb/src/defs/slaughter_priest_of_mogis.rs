use crate::helpers::*;
use crate::ids::SLAUGHTER_PRIEST_OF_MOGIS;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Slaughter-Priest of Mogis: Whenever you sacrifice a permanent, this creature gets +2/+0 until end of turn.
// {2}, Sacrifice another creature or an enchantment: This creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLAUGHTER_PRIEST_OF_MOGIS,
        "Slaughter-Priest of Mogis",
        "{B}{R}",
        &["Minotaur", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::permanent().you_control()),
            vec![],
            Effect::pump_self(2, 0),
        )
        .with_text("Whenever you sacrifice a permanent, this creature gets +2/+0 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().you_control().any_of(vec![
                    ObjectFilter::creature().other(),
                    ObjectFilter::permanent().with_type(CardType::Enchantment),
                ])),
            ],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
        )
        .with_text("{2}, Sacrifice another creature or an enchantment: This creature gains first strike until end of turn."),
    )
}
