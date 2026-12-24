use crate::helpers::creature_card_in_your_graveyard;
use crate::ids::PRIEST_OF_FELL_RITES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Priest of Fell Rites: {T}, Pay 3 life, Sacrifice this creature: Return target creature card from your graveyard to the battlefield. Activate only as a sorcery.
// Unearth {3}{W}{B} ({3}{W}{B}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PRIEST_OF_FELL_RITES, "Priest of Fell Rites", "{W}{B}", &["Human", "Warlock"], 2, 2)
        .with_ability(
            Ability::activated_sorcery(
                vec![Cost::Tap, Cost::PayLife(3), Cost::SacrificeThis],
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::put_onto_battlefield(Objects::Target(0)),
            )
            .with_text("{T}, Pay 3 life, Sacrifice this creature: Return target creature card from your graveyard to the battlefield. Activate only as a sorcery."),
        )
        .with_ability(Ability::unearth("{3}{W}{B}"))
}
