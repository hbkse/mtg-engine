use crate::ids::WHISPER_BLOOD_LITURGIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Whisper, Blood Liturgist: {T}, Sacrifice two creatures: Return target creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHISPER_BLOOD_LITURGIST,
        "Whisper, Blood Liturgist",
        "{3}{B}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::creature()),
                Cost::SacrificeMatching(ObjectFilter::creature()),
            ],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("{T}, Sacrifice two creatures: Return target creature card from your graveyard to the battlefield."),
    )
}
