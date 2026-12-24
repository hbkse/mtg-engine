use crate::helpers::*;
use crate::ids::SIVVIS_VALOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, PlayerRef};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sivvi's Valor: If you control a Plains, you may tap an untapped creature you control rather than pay this spell's mana cost.
// All damage that would be dealt to target creature this turn is dealt to you instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SIVVIS_VALOR, "Sivvi's Valor", "{2}{W}")
        // Rule 118.9.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: Some(control_at_least(
                ObjectFilter::permanent().subtype("Plains"),
                1,
            )),
            additional: vec![Cost::tap_matching(
                ObjectFilter::creature().you_control(),
                1,
            )],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::creature()],
            // Rule 614.9: redirection.
            DamageShield::to(DamageTo::Target(0))
                .redirect_to(DamageTo::Players(PlayerRef::Controller))
                .effect(),
        )
}
