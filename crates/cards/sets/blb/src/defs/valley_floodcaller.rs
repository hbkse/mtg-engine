use crate::helpers::*;
use crate::ids::VALLEY_FLOODCALLER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Valley Floodcaller: Flash
// You may cast noncreature spells as though they had flash.
// Whenever you cast a noncreature spell, Birds, Frogs, Otters, and Rats you control get +1/+1 until end of turn. Untap them.
pub fn card() -> CardDefinition {
    let group = || {
        ObjectFilter::permanent()
            .subtype("Bird")
            .subtype("Frog")
            .subtype("Otter")
            .subtype("Rat")
            .you_control()
    };
    CardDefinition::creature(
        VALLEY_FLOODCALLER,
        "Valley Floodcaller",
        "{2}{U}",
        &["Otter", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
        spells: noncreature_spell(),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Matching(group()),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                },
                Effect::Untap(Objects::Matching(group())),
            ]),
        )
        .with_text("Whenever you cast a noncreature spell, Birds, Frogs, Otters, and Rats you control get +1/+1 until end of turn. Untap them."),
    )
}
