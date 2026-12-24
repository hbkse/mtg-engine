use crate::helpers::*;
use crate::ids::EARTHEN_ALLY;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Earthen Ally: This creature gets +1/+0 for each color among Allies you control.
// {2}{W}{U}{B}{R}{G}: Earthbend 5. (Target land you control becomes a 0/0 creature with haste that's still a land. Put five +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EARTHEN_ALLY,
        "Earthen Ally",
        "{G}",
        &["Human", "Soldier", "Ally"],
        0,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        // Rule 105.1: the colors among them; colorless isn't one.
        power: Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::permanent().subtype("Ally").you_control()),
            what: Aggregate::DistinctColors,
        },
        toughness: Amount::Fixed(0),
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{2}{W}{U}{B}{R}{G}"))],
            vec![land_you_control()],
            Effect::earthbend(0, 5),
        )
        .with_text("{2}{W}{U}{B}{R}{G}: Earthbend 5."),
    )
}
