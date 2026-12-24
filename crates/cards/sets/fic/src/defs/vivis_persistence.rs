use crate::helpers::*;
use crate::ids::VIVIS_PERSISTENCE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Vivi's Persistence: Create a 0/1 black Wizard creature token with "Whenever you cast a noncreature spell, this token deals 1 damage to each opponent."
// Whenever your commander enters or attacks, you may pay {2}. If you do, return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    // Rule 903.3: your commander is your deck's, whoever controls it;
    // outside a Commander game there is none.
    let your_commander = || {
        ObjectFilter::permanent()
            .commander()
            .owned_by(ControllerFilter::You)
    };
    CardDefinition::instant(VIVIS_PERSISTENCE, "Vivi's Persistence", "{1}{R}")
        .spell(
            vec![],
            Effect::create_tokens(token("fic", token_ids::WIZARD_0_1_BLACK), 1),
        )
        .with_ability(
            // Rule 113.6k: it works from the graveyard.
            Ability::triggered_from_graveyard(
                Trigger::AnyOf(vec![
                    Trigger::enters(your_commander()),
                    Trigger::attacks(your_commander()),
                ]),
                None,
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{2}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                    otherwise: None,
                },
            )
            .with_text("Whenever your commander enters or attacks, you may pay {2}. If you do, return this card from your graveyard to your hand."),
        )
}
