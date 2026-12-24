use crate::helpers::*;
use crate::ids::FIREFLUX_SQUAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fireflux Squad: Haste
// Whenever this creature attacks, you may exile another target attacking creature you control. If you do, reveal cards from the top of your library until you reveal a creature card. Put that card onto the battlefield tapped and attacking and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FIREFLUX_SQUAD, "Fireflux Squad", "{3}{R}", &["Human", "Soldier"], 4, 3)
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(creatures_you_control().attacking().other())],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::exile(Objects::Target(0)).named("exiled"),
                        Effect::when(
                            Condition::AmountAtLeast {
                                amount: Amount::named("exiled"),
                                n: 1,
                            },
                            Effect::seq(vec![
                                Effect::RevealUntil {
                                    player: PlayerRef::Controller,
                                    filter: ObjectFilter::card_in_library()
                                        .with_type(CardType::Creature),
                                    destination: CardDestination::BattlefieldTapped,
                                    rest: RestDestination::BottomOfLibraryRandomOrder,
                                    count: None,
                                    choose: None,
                                }
                                .named("revealed"),
                                // Rule 508.4: it's attacking, but it never attacked.
                                Effect::PutIntoCombatAttacking(Objects::named("revealed")),
                            ]),
                        ),
                    ])),
                },
            )
            .with_text("Whenever this creature attacks, you may exile another target attacking creature you control. If you do, reveal cards from the top of your library until you reveal a creature card. Put that card onto the battlefield tapped and attacking and the rest on the bottom of your library in a random order."),
        )
}
