use crate::helpers::*;
use crate::ids::ROHGAHH_KHER_KEEP_OVERLORD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Rohgahh, Kher Keep Overlord: Other Kobolds you control get +2/+2.
// Whenever you cast a Kobold spell, you may pay {2}. If you do, create a 4/4 red Dragon creature token with flying.
// Whenever you cast a Dragon spell, create a 0/1 red Kobold creature token named Kobolds of Kher Keep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROHGAHH_KHER_KEEP_OVERLORD,
        "Rohgahh, Kher Keep Overlord",
        "{3}{B}{R}",
        &["Kobold", "Warrior"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Kobold")
            .you_control()
            .other(),
        2,
        2,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().subtype("Kobold")),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::create_tokens(
                    token("dmu", token_ids::DRAGON_4_4_RED_FLYING),
                    1,
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever you cast a Kobold spell, you may pay {2}. If you do, create a 4/4 red Dragon creature token with flying."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().subtype("Dragon")),
            vec![],
            Effect::create_tokens(token("dmu", token_ids::KOBOLDS_OF_KHER_KEEP), 1),
        )
        .with_text("Whenever you cast a Dragon spell, create a 0/1 red Kobold creature token named Kobolds of Kher Keep."),
    )
}
