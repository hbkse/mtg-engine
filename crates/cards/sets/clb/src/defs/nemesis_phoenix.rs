use crate::helpers::*;
use crate::ids::NEMESIS_PHOENIX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Nemesis Phoenix: Flying
// {2}{R}: Return this card from your graveyard to the battlefield tapped and attacking. Activate only during the declare attackers step and only if you're attacking two or more opponents.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NEMESIS_PHOENIX, "Nemesis Phoenix", "{3}{R}{R}", &["Phoenix"], 4, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            ice_age::only_if(from_graveyard(
                vec![mana("{2}{R}")],
                vec![],
                Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::This,
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: true,
                        counters: vec![],
                    }
                    .named("entered"),
                    // Rule 508.4: it enters attacking, never "attacked".
                    Effect::PutIntoCombatAttacking(Objects::named("entered")),
                ]),
                false,
            ), Condition::All(vec![
                Condition::DuringStep(Step::DeclareAttackers),
                Condition::AmountAtLeast {
                    amount: Amount::CountPlayers {
                        players: PlayerRef::EachOpponent,
                        condition: Box::new(one_exists(
                            creatures_you_control().attacking_player(ControllerFilter::ThatPlayer),
                        )),
                    },
                    n: 2,
                },
            ]))
            .with_text("{2}{R}: Return this card from your graveyard to the battlefield tapped and attacking. Activate only during the declare attackers step and only if you're attacking two or more opponents."),
        )
}
