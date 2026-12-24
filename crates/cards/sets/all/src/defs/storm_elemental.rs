use crate::helpers::*;
use crate::ids::STORM_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Storm Elemental: Flying
// {U}, Exile the top card of your library: Tap target creature with flying.
// {U}, Exile the top card of your library: If the exiled card is a snow land, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    let costs = || vec![mana("{U}"), Cost::ExileTopOfLibrary(1)];
    CardDefinition::creature(STORM_ELEMENTAL, "Storm Elemental", "{5}{U}", &["Elemental"], 3, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                costs(),
                vec![TargetSpec::object(
                    ObjectFilter::creature().with_keyword(Keyword::Flying),
                )],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("{U}, Exile the top card of your library: Tap target creature with flying."),
        )
        .with_ability(
            Ability::activated(
                costs(),
                vec![],
                Effect::If {
                    condition: Condition::Matches {
                        what: Objects::PaidForCost,
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Land)
                            .supertype(Supertype::Snow),
                    },
                    then: Box::new(Effect::pump_self(1, 1)),
                    otherwise: None,
                },
            )
            .with_text("{U}, Exile the top card of your library: If the exiled card is a snow land, this creature gets +1/+1 until end of turn."),
        )
}
