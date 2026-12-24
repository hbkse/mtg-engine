use crate::helpers::*;
use crate::ids::GLEAM_OF_AUTHORITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::*;
use mtg_engine_core::target::*;

// Gleam of Authority: Enchant creature
// Enchanted creature gets +1/+1 for each +1/+1 counter on other creatures you control.
// Enchanted creature has vigilance and "{W}, {T}: Bolster 1." (To bolster 1, choose a creature with the least toughness among creatures you control and put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    let others = || Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::creature()
                .you_control()
                .except(ObjectFilter::attached()),
        ),
        what: Aggregate::TotalCounters(CounterKind::PlusOnePlusOne),
    };
    CardDefinition::aura(
        GLEAM_OF_AUTHORITY,
        "Gleam of Authority",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: others(),
        toughness: others(),
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::Keyword(Keyword::Vigilance)),
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![mana("{W}"), Cost::Tap],
                vec![],
                Effect::bolster(Amount::Fixed(1)),
            )
            .with_text("{W}, {T}: Bolster 1."),
        ),
    }))
}
