use crate::helpers::*;
use crate::ids::AURIFICATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::*;
use mtg_engine_core::target::*;

// Aurification: Whenever a creature deals damage to you, put a gold counter on it.
// Each creature with a gold counter on it is a Wall in addition to its other creature types and has defender. (Those creatures can't attack.)
// When this enchantment leaves the battlefield, remove all gold counters from all creatures.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AURIFICATION, "Aurification", "{2}{W}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::creature(),
                    None,
                    DamageRecipient::Player(Who::You),
                ),
                vec![],
                put_counters(Objects::Triggering, gold(), 1),
            )
            .with_text("Whenever a creature deals damage to you, put a gold counter on it."),
        )
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: gilded(),
            changes: CharacteristicChanges {
                add_subtypes: strings(&["Wall"]),
                ..Default::default()
            },
        }))
        .with_ability(Ability::grant(gilded(), Keyword::Defender))
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::ForEachObject {
                    what: Objects::Matching(gilded()),
                    effect: Box::new(Effect::RemoveCounters {
                        from: Objects::Affected,
                        counter: gold(),
                        count: Amount::Quantity {
                            of: Objects::Affected,
                            what: Quantity::Counters(gold()),
                        },
                    }),
                },
            )
            .with_text("When this enchantment leaves the battlefield, remove all gold counters from all creatures."),
        )
}

fn gold() -> CounterKind {
    named("gold")
}

/// "Each creature with a gold counter on it".
fn gilded() -> ObjectFilter {
    ObjectFilter::creature().with_counter(gold())
}
