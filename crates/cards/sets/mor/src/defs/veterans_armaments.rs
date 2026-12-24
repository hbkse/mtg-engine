use crate::helpers::*;
use crate::ids::VETERANS_ARMAMENTS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Veteran's Armaments: Equipped creature has "Whenever this creature attacks or blocks, it gets +1/+1 until end of turn for each attacking creature."
// Whenever a Soldier creature enters, you may attach this Equipment to it.
// Equip {2}
pub fn card() -> CardDefinition {
    let attackers = || count(ObjectFilter::creature().attacking());
    CardDefinition::equipment(VETERANS_ARMAMENTS, "Veteran's Armaments", "{2}", "{2}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Soldier", "Equipment"])
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::AnyOf(vec![
                        Trigger::this_attacks(),
                        Trigger::Blocks {
                            what: ObjectFilter::attached_self(),
                            each_creature: false,
                            blocked: None,
                        },
                    ]),
                    vec![],
                    // Counted as it resolves.
                    Effect::Pump {
                        what: Objects::This,
                        power: attackers(),
                        toughness: attackers(),
                    },
                )
                .with_text("Whenever this creature attacks or blocks, it gets +1/+1 until end of turn for each attacking creature."),
            ),
        }))
        .with_ability(attach_on_enters("Soldier"))
}
