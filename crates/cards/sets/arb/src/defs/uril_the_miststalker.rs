use crate::helpers::*;
use crate::ids::URIL_THE_MISTSTALKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Uril, the Miststalker: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
// Uril gets +2/+2 for each Aura attached to it.
pub fn card() -> CardDefinition {
    let per_aura = || {
        Amount::Scaled(
            Box::new(count(
                ObjectFilter::permanent().subtype("Aura").attached_to_this(),
            )),
            2,
        )
    };
    CardDefinition::creature(
        URIL_THE_MISTSTALKER,
        "Uril, the Miststalker",
        "{2}{R}{G}{W}",
        &["Beast"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Hexproof])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: per_aura(),
        toughness: per_aura(),
    }))
}
