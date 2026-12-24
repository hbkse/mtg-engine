use crate::helpers::*;
use crate::ids::HAGRA_MAULING_HAGRA_BROODPIT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hagra Mauling: This spell costs {1} less to cast if an opponent controls no basic lands.
// Destroy target creature.
// // Hagra Broodpit: This land enters tapped.
// {T}: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HAGRA_MAULING_HAGRA_BROODPIT, "Hagra Mauling", "{2}{B}{B}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(Condition::AmountEquals {
                amount: count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .supertype(Supertype::Basic)
                        .opponent_controls(),
                ),
                n: 0,
            }),
        })
        .spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_modal_back_face(
            CardDefinition::land(HAGRA_MAULING_HAGRA_BROODPIT, "Hagra Broodpit")
                .with_ability(Ability::enters_tapped())
                .with_ability(Ability::tap_for_mana(ManaType::Black)),
        )
}
