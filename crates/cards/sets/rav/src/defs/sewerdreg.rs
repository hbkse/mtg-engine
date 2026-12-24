use crate::ids::SEWERDREG;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sewerdreg: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
// Sacrifice this creature: Exile target card from a graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SEWERDREG, "Sewerdreg", "{3}{B}{B}", &["Spirit"], 3, 3)
        .with_keywords(&[Keyword::Swampwalk])
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("Sacrifice this creature: Exile target card from a graveyard."),
        )
}
