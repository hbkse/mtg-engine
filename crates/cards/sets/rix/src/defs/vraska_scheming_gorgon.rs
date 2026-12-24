use crate::helpers::*;
use crate::ids::VRASKA_SCHEMING_GORGON;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vraska, Scheming Gorgon: +2: Creatures you control get +1/+0 until end of turn.
// −3: Destroy target creature.
// −10: Until end of turn, creatures you control gain deathtouch and "Whenever this creature deals damage to an opponent, that player loses the game."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        VRASKA_SCHEMING_GORGON,
        "Vraska, Scheming Gorgon",
        "{4}{B}{B}",
        "Vraska",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("+2: Creatures you control get +1/+0 until end of turn."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("−3: Destroy target creature."),
    )
    .with_ability(
        Ability::loyalty(
            -10,
            vec![],
            Effect::seq(vec![
                Effect::Continuous {
                    what: Objects::Matching(creatures_you_control()),
                    kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(
                        Keyword::Deathtouch,
                    ))),
                    until_end_of_turn: true,
                },
                Effect::Continuous {
                    what: Objects::Matching(creatures_you_control()),
                    kind: ContinuousEffectKind::GainAbility(Box::new(
                        Ability::triggered(
                            Trigger::deals_damage(
                                ObjectFilter::attached_self(),
                                None,
                                DamageRecipient::Player(Who::Opponent),
                            ),
                            vec![],
                            Effect::LoseGame {
                                player: PlayerRef::Triggering,
                            },
                        )
                        .with_text("Whenever this creature deals damage to an opponent, that player loses the game."),
                    )),
                    until_end_of_turn: true,
                },
            ]),
        )
        .with_text("−10: Until end of turn, creatures you control gain deathtouch and \"Whenever this creature deals damage to an opponent, that player loses the game.\""),
    )
}
