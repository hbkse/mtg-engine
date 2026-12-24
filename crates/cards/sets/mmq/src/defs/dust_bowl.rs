use crate::helpers::*;
use crate::ids::DUST_BOWL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dust Bowl: {T}: Add {C}.
// {3}, {T}, Sacrifice a land: Destroy target nonbasic land.
pub fn card() -> CardDefinition {
    CardDefinition::land(DUST_BOWL, "Dust Bowl")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{3}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                    ),
                ],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .not_supertype(Supertype::Basic),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{3}, {T}, Sacrifice a land: Destroy target nonbasic land."),
        )
}
