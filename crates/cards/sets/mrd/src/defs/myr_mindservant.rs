use crate::helpers::*;
use crate::ids::MYR_MINDSERVANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// Myr Mindservant: {2}, {T}: Shuffle your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYR_MINDSERVANT, "Myr Mindservant", "{1}", &["Myr"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![],
                Effect::Shuffle {
                    player: PlayerRef::Controller,
                },
            )
            .with_text("{2}, {T}: Shuffle your library."),
        )
}
