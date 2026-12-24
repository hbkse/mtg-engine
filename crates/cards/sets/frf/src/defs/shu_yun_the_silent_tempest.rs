use crate::helpers::*;
use crate::ids::SHU_YUN_THE_SILENT_TEMPEST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shu Yun, the Silent Tempest: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Whenever you cast a noncreature spell, you may pay {R/W}{R/W}. If you do, target creature gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHU_YUN_THE_SILENT_TEMPEST, "Shu Yun, the Silent Tempest", "{2}{U}", &["Human", "Monk"], 3, 2)
    .legendary()
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![TargetSpec::creature()],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana { mana: cost("{R/W}{R/W}"), life: 0 },
                then: Some(Box::new(Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike))),
                otherwise: None,
            },
        )
        .with_text("Whenever you cast a noncreature spell, you may pay {R/W}{R/W}. If you do, target creature gains double strike until end of turn."),
    )
}
