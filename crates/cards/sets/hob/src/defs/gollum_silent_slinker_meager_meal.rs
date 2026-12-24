use crate::ids::GOLLUM_SILENT_SLINKER_MEAGER_MEAL;
use mtg_engine_core::ability::Keyword::Menace;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Gollum, Silent Slinker: Menace (This creature can't be blocked except by two or more creatures.)
// // Meager Meal: Put a +1/+1 counter on up to one target creature. Target player gains 2 life. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLLUM_SILENT_SLINKER_MEAGER_MEAL,
        "Gollum, Silent Slinker",
        "{3}{B}",
        &["Halfling", "Horror"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Menace])
    .with_adventure(
        CardDefinition::sorcery(GOLLUM_SILENT_SLINKER_MEAGER_MEAL, "Meager Meal", "{B}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![
                    TargetSpec::creature().optional(),
                    TargetSpec::player().separate_word(),
                ],
                Effect::seq(vec![
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(1),
                    },
                    Effect::GainLife {
                        player: PlayerRef::Target(1),
                        amount: Amount::Fixed(2),
                    },
                ]),
            ),
    )
}
