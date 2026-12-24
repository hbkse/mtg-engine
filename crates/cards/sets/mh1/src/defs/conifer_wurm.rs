use crate::helpers::*;
use crate::ids::CONIFER_WURM;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Conifer Wurm: Trample
// {3}{G}: This creature gets +X/+X until end of turn, where X is the number of snow permanents you control.
pub fn card() -> CardDefinition {
    let x = || {
        count(
            ObjectFilter::permanent()
                .supertype(Supertype::Snow)
                .you_control(),
        )
    };
    CardDefinition::creature(CONIFER_WURM, "Conifer Wurm", "{4}{G}", &["Wurm"], 4, 4)
        .with_supertype(Supertype::Snow)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::activated(
                vec![mana("{3}{G}")],
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: x(),
                    toughness: x(),
                },
            )
            .with_text("{3}{G}: This creature gets +X/+X until end of turn, where X is the number of snow permanents you control."),
        )
}
