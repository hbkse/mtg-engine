use crate::ids::NIGHTSKY_MIMIC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Nightsky Mimic: Whenever you cast a spell that's both white and black, this creature has base power and toughness 4/4 until end of turn and gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NIGHTSKY_MIMIC, "Nightsky Mimic", "{1}{W/B}", &["Shapeshifter"], 2, 1)
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(
                    ObjectFilter::spell()
                        .color(Color::White)
                        .with(Predicate::Color(vec![Color::Black])),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::set_base_power_toughness(
                        Objects::This,
                        Amount::Fixed(4),
                        Amount::Fixed(4),
                        true,
                    ),
                    Effect::gain_keyword(Objects::This, Keyword::Flying),
                ]),
            )
            .with_text("Whenever you cast a spell that's both white and black, this creature has base power and toughness 4/4 until end of turn and gains flying until end of turn."),
        )
}
