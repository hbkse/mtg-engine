use crate::helpers::*;
use crate::ids::MYOJIN_OF_CRYPTIC_DREAMS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Myojin of Cryptic Dreams: Myojin of Cryptic Dreams enters with an indestructible counter on it if you cast it from your hand.
// Remove an indestructible counter from Myojin of Cryptic Dreams: Copy target permanent spell you control three times. (The copies become tokens.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MYOJIN_OF_CRYPTIC_DREAMS,
        "Myojin of Cryptic Dreams",
        "{5}{U}{U}{U}",
        &["Spirit"],
        3,
        3,
    )
    .legendary()
    // Rule 614.1c; an indestructible counter gives the keyword (122.1b).
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: named("indestructible"),
        count: Amount::Fixed(1),
        condition: Some(Condition::CastFromHand),
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: named("indestructible"),
                count: 1,
            }],
            vec![TargetSpec::object(
                ObjectFilter::spell()
                    .any_type(&[
                        CardType::Artifact,
                        CardType::Creature,
                        CardType::Enchantment,
                        CardType::Planeswalker,
                        CardType::Battle,
                    ])
                    .you_control(),
            )],
            // Rule 707.10f: the copies become tokens as they resolve; their
            // targets, if any, stay the same (ruling).
            Effect::copy_spell_same_targets(0).times(3),
        )
        .with_text("Remove an indestructible counter from Myojin of Cryptic Dreams: Copy target permanent spell you control three times."),
    )
}
