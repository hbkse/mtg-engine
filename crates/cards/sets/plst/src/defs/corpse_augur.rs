use crate::helpers::*;
use crate::ids::CORPSE_AUGUR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Corpse Augur: When this creature dies, you draw X cards and you lose X life, where X is the number of creature cards in target player's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CORPSE_AUGUR, "Corpse Augur", "{3}{B}", &["Zombie", "Wizard"], 4, 2).with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::player()],
            Effect::seq(vec![
                // Rule 608.2h: X is determined once.
                Effect::call_amount(
                    "x",
                    count(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Creature)
                            .owned_by(ControllerFilter::TargetPlayer(0)),
                    ),
                ),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::named("x"),
                },
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::named("x"),
                },
            ]),
        )
        .with_text("When this creature dies, you draw X cards and you lose X life, where X is the number of creature cards in target player's graveyard."),
    )
}
