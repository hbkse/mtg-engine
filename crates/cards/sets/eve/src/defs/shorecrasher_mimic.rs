use crate::ids::SHORECRASHER_MIMIC;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Shorecrasher Mimic: Whenever you cast a spell that's both green and blue, this creature has base power and toughness 5/3 until end of turn and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHORECRASHER_MIMIC,
        "Shorecrasher Mimic",
        "{1}{G/U}",
        &["Shapeshifter"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(
                ObjectFilter::spell()
                    .color(Color::Green)
                    .with(Predicate::Color(vec![Color::Blue])),
            ),
            vec![],
            Effect::seq(vec![
                Effect::set_base_power_toughness(
                    Objects::This,
                    Amount::Fixed(5),
                    Amount::Fixed(3),
                    true,
                ),
                Effect::gain_keyword(Objects::This, Keyword::Trample),
            ]),
        )
        .with_text("Whenever you cast a spell that's both green and blue, this creature has base power and toughness 5/3 until end of turn and gains trample until end of turn."),
    )
}
