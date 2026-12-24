use crate::helpers::*;
use crate::ids::DREADWURM;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Dreadwurm: Landfall — Whenever a land you control enters, this creature gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DREADWURM, "Dreadwurm", "{4}{B}", &["Wurm", "Horror"], 5, 4)
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                Effect::gain_keyword(Objects::This, Indestructible),
            )
            .with_text("Landfall — Whenever a land you control enters, this creature gains indestructible until end of turn."),
        )
}
