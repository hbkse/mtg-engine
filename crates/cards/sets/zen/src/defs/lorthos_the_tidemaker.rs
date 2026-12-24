use crate::helpers::*;
use crate::ids::LORTHOS_THE_TIDEMAKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lorthos, the Tidemaker: Whenever Lorthos attacks, you may pay {8}. If you do, tap up to eight target permanents. Those permanents don't untap during their controllers' next untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LORTHOS_THE_TIDEMAKER, "Lorthos, the Tidemaker", "{5}{U}{U}{U}", &["Octopus"], 8, 8)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(ObjectFilter::permanent()).up_to(Amount::Fixed(8))],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{8}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::seq(vec![
                        Effect::Tap(Objects::EachTarget),
                        Effect::doesnt_untap_during_next_untap_step(Objects::EachTarget, None),
                    ]))),
                    otherwise: None,
                },
            )
            .with_text("Whenever Lorthos attacks, you may pay {8}. If you do, tap up to eight target permanents. Those permanents don't untap during their controllers' next untap steps."),
        )
}
