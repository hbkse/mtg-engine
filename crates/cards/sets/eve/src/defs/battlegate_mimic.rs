use crate::ids::BATTLEGATE_MIMIC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Battlegate Mimic: Whenever you cast a spell that's both red and white, this creature has base power and toughness 4/2 until end of turn and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BATTLEGATE_MIMIC, "Battlegate Mimic", "{1}{R/W}", &["Shapeshifter"], 2, 1)
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(
                    ObjectFilter::spell()
                        .color(Color::Red)
                        .with(Predicate::Color(vec![Color::White])),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::set_base_power_toughness(
                        Objects::This,
                        Amount::Fixed(4),
                        Amount::Fixed(2),
                        true,
                    ),
                    Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
                ]),
            )
            .with_text("Whenever you cast a spell that's both red and white, this creature has base power and toughness 4/2 until end of turn and gains first strike until end of turn."),
        )
}
