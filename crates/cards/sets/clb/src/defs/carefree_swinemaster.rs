use crate::helpers::*;
use crate::ids::CAREFREE_SWINEMASTER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Carefree Swinemaster: Whenever this creature attacks, you may pay {1}{G}. If you do, create a 2/2 green Boar creature token that's tapped and attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CAREFREE_SWINEMASTER, "Carefree Swinemaster", "{2}{G}", &["Gnome", "Ranger"], 1, 4)
        .with_ability(
            Ability::when_attacks(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}{G}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::create_tokens(token("clb", token_ids::BOAR_2_2_GREEN), 1)
                        .tokens_tapped()
                        .named("created"),
                    // Rule 508.4: it enters attacking.
                    Effect::PutIntoCombatAttacking(Objects::named("created")),
                ]))),
                otherwise: None,
            })
            .with_text("Whenever this creature attacks, you may pay {1}{G}. If you do, create a 2/2 green Boar creature token that's tapped and attacking."),
        )
}
