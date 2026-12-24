use crate::helpers::*;
use crate::ids::MTENDA_LION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, Effect, Objects, PlayerRef, ResolutionCost};

// Mtenda Lion: Whenever this creature attacks, defending player may pay {U}. If that player does, prevent all combat damage that would be dealt by this creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MTENDA_LION, "Mtenda Lion", "{G}", &["Cat"], 2, 1).with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::DefendingPlayer,
                cost: ResolutionCost::Mana {
                    mana: cost("{U}"),
                    life: 0,
                },
                then: Some(Box::new(
                    DamageShield::dealt_by(Objects::This).combat().effect(),
                )),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, defending player may pay {U}. If that player does, prevent all combat damage that would be dealt by this creature this turn."),
    )
}
