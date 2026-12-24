use crate::helpers::*;
use crate::ids::BLAST_ZONE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Blast Zone: This land enters with a charge counter on it.
// {T}: Add {C}.
// {X}{X}, {T}: Put X charge counters on this land.
// {3}, {T}, Sacrifice this land: Destroy each nonland permanent with mana value equal to the number of charge counters on this land.
pub fn card() -> CardDefinition {
    // Rule 608.2h: its last known information, the counters on it as it
    // was sacrificed to pay the cost.
    let charge = Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("charge")),
    };
    CardDefinition::land(BLAST_ZONE, "Blast Zone")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("charge"),
            count: Amount::Fixed(1),
            condition: None,
        }))
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{X}{X}"), Cost::Tap],
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: named("charge"),
                    count: Amount::X,
                },
            )
            .with_text("{X}{X}, {T}: Put X charge counters on this land."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::Destroy(Objects::Matching(
                    nonland_permanent().mana_value_amount(charge),
                )),
            )
            .with_text("{3}, {T}, Sacrifice this land: Destroy each nonland permanent with mana value equal to the number of charge counters on this land."),
        )
}
