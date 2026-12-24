use crate::helpers::*;
use crate::ids::MANTIS_ENGINE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};

// Mantis Engine: {2}: This creature gains flying until end of turn. (It can't be blocked except by creatures with flying or reach.)
// {2}: This creature gains first strike until end of turn. (It deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MANTIS_ENGINE, "Mantis Engine", "{5}", &["Insect"], 3, 3)
        .also_type(Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![],
                Effect::gain_keyword(Objects::This, Flying),
            )
            .with_text("{2}: This creature gains flying until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![],
                Effect::gain_keyword(Objects::This, FirstStrike),
            )
            .with_text("{2}: This creature gains first strike until end of turn."),
        )
}
