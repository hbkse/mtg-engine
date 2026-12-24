use crate::helpers::*;
use crate::ids::ESTWALD_SHIELDBASHER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Estwald Shieldbasher: Whenever this creature attacks, you may pay {1}. If you do, it gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ESTWALD_SHIELDBASHER, "Estwald Shieldbasher", "{3}{W}", &["Human", "Soldier"], 4, 2)
        .with_ability(
            Ability::when_attacks(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::gain_keyword(
                    Objects::This,
                    Keyword::Indestructible,
                ))),
                otherwise: None,
            })
            .with_text("Whenever this creature attacks, you may pay {1}. If you do, it gains indestructible until end of turn."),
        )
}
