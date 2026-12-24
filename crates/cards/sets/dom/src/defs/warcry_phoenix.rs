use crate::helpers::*;
use crate::ids::WARCRY_PHOENIX;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Warcry Phoenix: Flying, haste
// Whenever you attack with three or more creatures, you may pay {2}{R}. If you do, return this card from your graveyard to the battlefield tapped and attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WARCRY_PHOENIX, "Warcry Phoenix", "{3}{R}", &["Phoenix"], 2, 2)
        .with_keywords(&[Flying, Haste])
        .with_ability(
            Ability::triggered_from_graveyard(
                Trigger::attack(Who::You, 3),
                None,
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{2}{R}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::seq(vec![
                        Effect::PutOntoBattlefield {
                            what: Objects::This,
                            owner_controls: false,
                            tapped: true,
                            counters: vec![],
                            under: None,
                            attached_to: None,
                        }.named("entered"),
                        // Rule 508.4: it's attacking, but it never attacked.
                        Effect::PutIntoCombatAttacking(Objects::named("entered")),
                    ]))),
                    otherwise: None,
                },
            )
            .with_text("Whenever you attack with three or more creatures, you may pay {2}{R}. If you do, return this card from your graveyard to the battlefield tapped and attacking."),
        )
}
