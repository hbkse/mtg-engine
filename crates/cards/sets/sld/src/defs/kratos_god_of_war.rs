use crate::helpers::*;
use crate::ids::KRATOS_GOD_OF_WAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Kratos, God of War: Double strike
// All creatures have haste.
// At the beginning of each player's end step, Kratos deals damage to that player equal to the number of creatures that player controls that didn't attack this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KRATOS_GOD_OF_WAR, "Kratos, God of War", "{R}{R}{R}", &["God", "Warrior"], 2, 3)
        .legendary()
        .with_keywords(&[Keyword::DoubleStrike])
        .with_ability(Ability::grant(ObjectFilter::creature(), Keyword::Haste))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::Any),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: count(
                        ObjectFilter::creature()
                            .triggering_player_controls()
                            .with(!Predicate::AttackedThisTurn),
                    ),
                },
            )
            .with_text("At the beginning of each player's end step, Kratos deals damage to that player equal to the number of creatures that player controls that didn't attack this turn."),
        )
}
