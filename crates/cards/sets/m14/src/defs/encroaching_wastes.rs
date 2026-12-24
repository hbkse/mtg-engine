use crate::helpers::*;
use crate::ids::ENCROACHING_WASTES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Encroaching Wastes: {T}: Add {C}.
// {4}, {T}, Sacrifice this land: Destroy target nonbasic land.
pub fn card() -> CardDefinition {
    CardDefinition::land(ENCROACHING_WASTES, "Encroaching Wastes")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .not_supertype(Supertype::Basic),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{4}, {T}, Sacrifice this land: Destroy target nonbasic land."),
        )
}
