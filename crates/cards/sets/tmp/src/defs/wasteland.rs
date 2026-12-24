use crate::ids::WASTELAND;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wasteland: {T}: Add {C}.
// {T}, Sacrifice this land: Destroy target nonbasic land.
pub fn card() -> CardDefinition {
    CardDefinition::land(WASTELAND, "Wasteland")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .not_supertype(Supertype::Basic),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{T}, Sacrifice this land: Destroy target nonbasic land."),
        )
}
