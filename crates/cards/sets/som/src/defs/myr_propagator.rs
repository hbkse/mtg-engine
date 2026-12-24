use crate::helpers::*;
use crate::ids::MYR_PROPAGATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Myr Propagator: {3}, {T}: Create a token that's a copy of this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYR_PROPAGATOR, "Myr Propagator", "{3}", &["Myr"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                token_copy(Objects::This, Default::default()),
            )
            .with_text("{3}, {T}: Create a token that's a copy of this creature."),
        )
}
