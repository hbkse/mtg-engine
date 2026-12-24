use crate::helpers::*;
use crate::ids::ELECTROSTATIC_FIELD;
use mtg_engine_core::ability::{Ability, Keyword::Defender};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Electrostatic Field: Defender
// Whenever you cast an instant or sorcery spell, this creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELECTROSTATIC_FIELD,
        "Electrostatic Field",
        "{1}{R}",
        &["Wall"],
        0,
        4,
    )
    .with_keywords(&[Defender])
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachOpponent),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever you cast an instant or sorcery spell, this creature deals 1 damage to each opponent."),
    )
}
