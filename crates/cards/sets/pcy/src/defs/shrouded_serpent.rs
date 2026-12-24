use crate::helpers::*;
use crate::ids::SHROUDED_SERPENT;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Shrouded Serpent: Whenever this creature attacks, defending player may pay {4}. If that player doesn't, this creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHROUDED_SERPENT,
        "Shrouded Serpent",
        "{4}{U}{U}{U}",
        &["Serpent"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            // Rule 118.12: the defending player may pay.
            Effect::PayOrElse {
                payer: PlayerRef::DefendingPlayer,
                cost: ResolutionCost::Mana {
                    mana: cost("{4}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::restrict(
                    Objects::This,
                    Restriction::CantBeBlocked,
                ))),
            },
        )
        .with_text("Whenever this creature attacks, defending player may pay {4}. If that player doesn't, this creature can't be blocked this turn."),
    )
}
