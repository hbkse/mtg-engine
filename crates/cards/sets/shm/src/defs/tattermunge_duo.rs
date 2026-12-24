use crate::ids::TATTERMUNGE_DUO;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Tattermunge Duo: Whenever you cast a red spell, this creature gets +1/+1 until end of turn.
// Whenever you cast a green spell, this creature gains forestwalk until end of turn. (It can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TATTERMUNGE_DUO,
        "Tattermunge Duo",
        "{2}{R/G}",
        &["Goblin", "Warrior", "Shaman"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(Color::Red)),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever you cast a red spell, this creature gets +1/+1 until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(Color::Green)),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Forestwalk),
        )
        .with_text("Whenever you cast a green spell, this creature gains forestwalk until end of turn. (It can't be blocked as long as defending player controls a Forest.)"),
    )
}
