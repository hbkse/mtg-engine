use crate::helpers::*;
use crate::ids::PHYREXIAS_CORE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Phyrexia's Core: {T}: Add {C}.
// {1}, {T}, Sacrifice an artifact: You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::land(PHYREXIAS_CORE, "Phyrexia's Core")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent().with_type(CardType::Artifact),
                    ),
                ],
                vec![],
                Effect::gain_life(1),
            )
            .with_text("{1}, {T}, Sacrifice an artifact: You gain 1 life."),
        )
}
