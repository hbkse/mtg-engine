use crate::helpers::*;
use crate::ids::LOYAL_UNICORN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Loyal Unicorn: Vigilance
// Lieutenant — At the beginning of combat on your turn, if you control your commander, prevent all combat damage that would be dealt to creatures you control this turn. Other creatures you control gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOYAL_UNICORN, "Loyal Unicorn", "{3}{W}", &["Unicorn"], 3, 4)
        .with_keywords(&[Keyword::Vigilance])
        // Rule 611.2c: the prevention covers creatures you control as the
        // damage would be dealt; the creatures gaining vigilance are fixed
        // as this resolves.
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                you_control_your_commander(),
                vec![],
                Effect::seq(vec![
                    DamageShield::to(DamageTo::Each(creatures_you_control()))
                        .combat()
                        .effect(),
                    Effect::gain_keyword(
                        Objects::Matching(creatures_you_control().other()),
                        Keyword::Vigilance,
                    ),
                ]),
            )
            .with_text("Lieutenant — At the beginning of combat on your turn, if you control your commander, prevent all combat damage that would be dealt to creatures you control this turn. Other creatures you control gain vigilance until end of turn."),
        )
}
