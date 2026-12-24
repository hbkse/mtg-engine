use crate::helpers::*;
use crate::ids::SECRET_ARCADE_DUSTY_PARLOR;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Secret Arcade // Dusty Parlor
// Secret Arcade: Nonland permanents you control and permanent spells you control are enchantments in addition to their other types.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Dusty Parlor: Whenever you cast an enchantment spell, put a number of +1/+1 counters equal to that spell's mana value on up to one target creature.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = SECRET_ARCADE_DUSTY_PARLOR;
    // Rule 613.1d: one static per place the objects can be.
    let are_enchantments = |filter: ObjectFilter| {
        Ability::Static(StaticAbility::SetCharacteristics {
            filter,
            changes: CharacteristicChanges {
                add_types: vec![CardType::Enchantment],
                ..Default::default()
            },
        })
    };
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Secret Arcade", "{4}{W}")
            .with_subtypes(&["Room"])
            .with_ability(are_enchantments(nonland_permanent().you_control()))
            .with_ability(are_enchantments(
                ObjectFilter::spell()
                    .any_type(&CardType::PERMANENT_TYPES)
                    .you_control(),
            )),
        CardDefinition::enchantment(id, "Dusty Parlor", "{2}{W}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Enchantment)),
                    vec![TargetSpec::creature().optional()],
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::PlusOnePlusOne,
                        count: that_spells_mana_value(),
                    },
                )
                .with_text("Whenever you cast an enchantment spell, put a number of +1/+1 counters equal to that spell's mana value on up to one target creature."),
            ),
    )
}
