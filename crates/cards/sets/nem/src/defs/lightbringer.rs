use crate::ids::LIGHTBRINGER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lightbringer: {T}, Sacrifice this creature: Exile target black creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIGHTBRINGER,
        "Lightbringer",
        "{2}{W}",
        &["Kor", "Rebel"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::creature().color(Color::Black),
            )],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("{T}, Sacrifice this creature: Exile target black creature."),
    )
}
