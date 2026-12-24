use crate::ids::WOODLURKER_MIMIC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Woodlurker Mimic: Whenever you cast a spell that's both black and green, this creature has base power and toughness 4/5 until end of turn and gains wither until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WOODLURKER_MIMIC, "Woodlurker Mimic", "{1}{B/G}", &["Shapeshifter"], 2, 1)
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(
                    ObjectFilter::spell()
                        .color(Color::Black)
                        .with(Predicate::Color(vec![Color::Green])),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::set_base_power_toughness(
                        Objects::This,
                        Amount::Fixed(4),
                        Amount::Fixed(5),
                        true,
                    ),
                    Effect::gain_keyword(Objects::This, Keyword::Wither),
                ]),
            )
            .with_text("Whenever you cast a spell that's both black and green, this creature has base power and toughness 4/5 until end of turn and gains wither until end of turn."),
        )
}
