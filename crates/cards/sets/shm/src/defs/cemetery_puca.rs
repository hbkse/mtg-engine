use crate::helpers::*;
use crate::ids::CEMETERY_PUCA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cemetery Puca: Whenever a creature dies, you may pay {1}. If you do, this creature becomes a copy of that creature, except it has this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CEMETERY_PUCA,
        "Cemetery Puca",
        "{1}{U/B}{U/B}",
        &["Shapeshifter"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            // The creature that died is judged as it last existed (rule
            // 603.10a).
            Trigger::dies(ObjectFilter::creature()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                // Rules 707.2 / 707.9a: no duration.
                then: Some(Box::new(Effect::BecomeCopy {
                    what: Objects::This,
                    of: Objects::Triggering,
                    except: CopyExceptions::default(),
                    keep_this_ability: true,
                    until_end_of_turn: false,
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever a creature dies, you may pay {1}. If you do, this creature becomes a copy of that creature, except it has this ability."),
    )
}
