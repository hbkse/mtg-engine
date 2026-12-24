use crate::helpers::*;
use crate::ids::YASOVA_DRAGONCLAW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Yasova Dragonclaw: Trample
// At the beginning of combat on your turn, you may pay {1}{U/R}{U/R}. If you do, gain control of target creature an opponent controls with power less than Yasova Dragonclaw's power until end of turn, untap that creature, and it gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(YASOVA_DRAGONCLAW, "Yasova Dragonclaw", "{2}{G}", &["Human", "Warrior"], 4, 2)
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(opponents_creature().max_power_amount(Amount::Plus(
                Box::new(Amount::Quantity { of: Objects::This, what: Quantity::Power }),
                -1,
            )))],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana { mana: cost("{1}{U/R}{U/R}"), life: 0 },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::GainControl { what: Objects::Target(0), player: PlayerRef::Controller, until_end_of_turn: true },
                    Effect::Untap(Objects::Target(0)),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                ]))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of combat on your turn, you may pay {1}{U/R}{U/R}. If you do, gain control of target creature an opponent controls with power less than Yasova Dragonclaw's power until end of turn, untap that creature, and it gains haste until end of turn."),
    )
}
