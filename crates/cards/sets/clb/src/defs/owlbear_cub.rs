use crate::helpers::*;
use crate::ids::OWLBEAR_CUB;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Owlbear Cub: Mama's Coming — Whenever this creature attacks a player who controls eight or more lands, look at the top eight cards of your library. You may put a creature card from among them onto the battlefield tapped and attacking that player. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OWLBEAR_CUB, "Owlbear Cub", "{2}{G}", &["Bird", "Bear"], 3, 3)
        .with_ability(
            Ability::triggered(
                // Rules 508.3f / 603.2: attacking a player, not a
                // planeswalker, and the lands are counted only as it attacks.
                Trigger::While {
                    trigger: Box::new(Trigger::this_attacks()),
                    condition: Condition::All(vec![
                        Condition::Matches {
                            what: Objects::This,
                            filter: ObjectFilter::creature()
                                .attacking_player(ControllerFilter::Any),
                        },
                        Condition::AmountAtLeast {
                            amount: count(
                                ObjectFilter::permanent()
                                    .with_type(CardType::Land)
                                    .controlled_by(ControllerFilter::DefendingPlayer),
                            ),
                            n: 8,
                        },
                    ]),
                },
                vec![],
                Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibrary(8),
                        filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                        min: 0,
                        max: 1,
                        destination: CardDestination::BattlefieldTapped,
                        rest: RestDestination::BottomOfLibraryRandomOrder,
                        together: vec![],
                    }
                    .named("entered"),
                    // Rule 508.4: put onto the battlefield attacking.
                    Effect::PutIntoCombatAttackingPlayer {
                        what: Objects::named("entered"),
                        player: PlayerRef::DefendingPlayer,
                    },
                ]),
            )
            .with_text("Mama's Coming — Whenever this creature attacks a player who controls eight or more lands, look at the top eight cards of your library. You may put a creature card from among them onto the battlefield tapped and attacking that player. Put the rest on the bottom of your library in a random order."),
        )
}
