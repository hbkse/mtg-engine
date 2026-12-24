use crate::ids::KHALNI_HYDRA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::ObjectFilter;

// Khalni Hydra: This spell costs {G} less to cast for each green creature you control. Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KHALNI_HYDRA,
        "Khalni Hydra",
        "{G}{G}{G}{G}{G}{G}{G}{G}",
        &["Hydra"],
        8,
        8,
    )
    .with_ability(Ability::CostsLessMana {
        mana: ManaCost::parse("{G}").unwrap(),
        times: Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::creature().you_control().color(Color::Green)),
            what: Aggregate::Count,
        },
    })
    .with_keywords(&[Keyword::Trample])
}
