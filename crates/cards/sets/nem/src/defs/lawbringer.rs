use crate::ids::LAWBRINGER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lawbringer: {T}, Sacrifice this creature: Exile target red creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LAWBRINGER, "Lawbringer", "{2}{W}", &["Kor", "Rebel"], 2, 2)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::creature().color(Color::Red),
                )],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("{T}, Sacrifice this creature: Exile target red creature."),
        )
}
