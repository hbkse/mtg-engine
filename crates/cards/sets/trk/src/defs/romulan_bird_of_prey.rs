use crate::helpers::*;
use crate::ids::ROMULAN_BIRD_OF_PREY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::mechanics::station::charge;
use mtg_engine_core::target::ObjectFilter;

// Romulan Bird-of-Prey: Cloaking Device — As long as this Spacecraft isn't a creature, it has hexproof.
// Whenever you cast a noncreature spell, if this Spacecraft isn't a creature, put two charge counters on it.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
// 8+ | Flying
pub fn card() -> CardDefinition {
    let not_creature = || Condition::Matches {
        what: Objects::This,
        filter: ObjectFilter::attached_self().not_type(CardType::Creature),
    };
    CardDefinition::artifact(ROMULAN_BIRD_OF_PREY, "Romulan Bird-of-Prey", "{1}{U}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(4, 4)
        .with_ability(Ability::as_long_as(
            not_creature(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
            },
        ))
        .with_ability(
            Ability::triggered_if(
                Trigger::casts(Who::You, noncreature_spell()),
                not_creature(),
                vec![],
                put_counters(Objects::This, charge(), 2),
            )
            .with_text("Whenever you cast a noncreature spell, if this Spacecraft isn't a creature, put two charge counters on it."),
        )
        .with_ability(Ability::station())
        .station_symbol(8, vec![Ability::Keyword(Keyword::Flying)], true)
}
