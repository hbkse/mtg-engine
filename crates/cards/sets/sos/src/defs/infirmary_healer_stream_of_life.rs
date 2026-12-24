use crate::ids::INFIRMARY_HEALER_STREAM_OF_LIFE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Infirmary Healer: This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Stream of Life: Target player gains X life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INFIRMARY_HEALER_STREAM_OF_LIFE,
        "Infirmary Healer",
        "{1}{G}",
        &["Cat", "Cleric"],
        2,
        3,
    )
    .with_ability(Ability::enters_prepared())
    .with_prepare_spell(
        CardDefinition::sorcery(INFIRMARY_HEALER_STREAM_OF_LIFE, "Stream of Life", "{X}{G}").spell(
            vec![TargetSpec::player()],
            Effect::GainLife {
                player: PlayerRef::Target(0),
                amount: Amount::X,
            },
        ),
    )
}
