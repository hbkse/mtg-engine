use crate::ids::ANOWON_THE_RUIN_SAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Anowon, the Ruin Sage: At the beginning of your upkeep, each player sacrifices a non-Vampire creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANOWON_THE_RUIN_SAGE, "Anowon, the Ruin Sage", "{3}{B}{B}", &["Vampire", "Shaman"], 4, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                // Rule 101.4 (ruling): each player chooses in turn order,
                // then all of them are sacrificed at once.
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachPlayer,
                    filter: ObjectFilter::creature().not_subtype("Vampire"),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of your upkeep, each player sacrifices a non-Vampire creature of their choice."),
        )
}
