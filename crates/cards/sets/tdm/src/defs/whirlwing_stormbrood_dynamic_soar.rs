use crate::helpers::*;
use crate::ids::WHIRLWING_STORMBROOD_DYNAMIC_SOAR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Whirlwing Stormbrood: Flash
// Flying
// You may cast sorcery spells and Dragon spells as though they had flash.
// // Dynamic Soar: Put three +1/+1 counters on target creature you control. (Then shuffle this card into its owner's library.)
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(
        WHIRLWING_STORMBROOD_DYNAMIC_SOAR,
        "Whirlwing Stormbrood",
        "{4}{U}",
        &["Dragon"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
        spells: any().any_of(vec![
            any().with_type(CardType::Sorcery),
            any().subtype("Dragon"),
        ]),
    }))
    .with_omen(
        CardDefinition::sorcery(WHIRLWING_STORMBROOD_DYNAMIC_SOAR, "Dynamic Soar", "{2}{G}")
            .with_subtypes(&["Omen"])
            .spell(
                vec![TargetSpec::creature().you_control()],
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 3),
            ),
    )
}
