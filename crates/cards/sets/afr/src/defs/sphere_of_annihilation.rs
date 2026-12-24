use crate::helpers::{creature_or_planeswalker, named};
use crate::ids::SPHERE_OF_ANNIHILATION;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sphere of Annihilation: This artifact enters with X void counters on it.
// At the beginning of your upkeep, exile this artifact, all creatures and planeswalkers with mana value less than or equal to the number of void counters on it, and all creature and planeswalker cards in graveyards with mana value less than or equal to the number of void counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SPHERE_OF_ANNIHILATION, "Sphere of Annihilation", "{X}{B}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("void"),
            count: Amount::X,
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::exile(Objects::Matching(
                    ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        ObjectFilter::attached_self(),
                        creature_or_planeswalker().max_mana_value_amount(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(named("void")),
                        }),
                        ObjectFilter::card_in_graveyard()
                            .any_type(&[CardType::Creature, CardType::Planeswalker])
                            .max_mana_value_amount(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(named("void")),
                        }),
                    ]),
                )),
            )
            .with_text("At the beginning of your upkeep, exile this artifact, all creatures and planeswalkers with mana value less than or equal to the number of void counters on it, and all creature and planeswalker cards in graveyards with mana value less than or equal to the number of void counters on it."),
        )
}
