use crate::helpers::*;
use crate::ids::AINOK_ARTILLERIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Ainok Artillerist: This creature has reach as long as it has a +1/+1 counter on it. (It can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AINOK_ARTILLERIST,
        "Ainok Artillerist",
        "{2}{G}",
        &["Dog", "Archer"],
        4,
        1,
    )
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::creature().with_counter(CounterKind::PlusOnePlusOne),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Reach)),
        },
    ))
}
