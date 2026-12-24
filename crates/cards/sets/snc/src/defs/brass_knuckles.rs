use crate::ids::BRASS_KNUCKLES;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Brass Knuckles: When you cast this spell, copy it. (The copy becomes a token.)
// Equipped creature has double strike as long as two or more Equipment are attached to it.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BRASS_KNUCKLES, "Brass Knuckles", "{4}", "{1}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![],
                Effect::copy_spell_same_targets(Objects::Triggering),
            )
            .with_text("When you cast this spell, copy it."),
        )
        .with_ability(Ability::as_long_as(
            // Includes this Equipment itself, attached to the creature.
            Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::permanent()
                            .subtype("Equipment")
                            .attached_to_same_object(),
                    ),
                    what: Aggregate::Count,
                },
                n: 2,
            },
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached(),
                ability: Box::new(Ability::Keyword(Keyword::DoubleStrike)),
            },
        ))
}
