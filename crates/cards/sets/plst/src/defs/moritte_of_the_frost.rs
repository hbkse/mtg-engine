use crate::ids::MORITTE_OF_THE_FROST;
use mtg_engine_core::ability::{
    Ability, CopyCountersIf, CopyExceptions, Keyword::*, StaticAbility,
};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Moritte of the Frost: Changeling (This card is every creature type.)
// You may have Moritte enter as a copy of a permanent you control, except it's legendary and snow in addition to its other types and, if it's a creature, it enters with two additional +1/+1 counters on it and has changeling.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MORITTE_OF_THE_FROST,
        "Moritte of the Frost",
        "{2}{G}{U}{U}",
        &["Shapeshifter"],
        0,
        0,
    )
    .legendary()
    .with_supertype(Supertype::Snow)
    .with_keywords(&[Changeling])
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::permanent().you_control(),
        // Rules 707.9b / 707.9f: the supertypes always; the counters and
        // changeling only if the copy is a creature.
        except: CopyExceptions {
            add_supertypes: vec![Supertype::Legendary, Supertype::Snow],
            counters_if: vec![(
                CopyCountersIf::CopyIs(CardType::Creature),
                CounterKind::PlusOnePlusOne,
                2,
            )],
            add_abilities_if: vec![(
                CopyCountersIf::CopyIs(CardType::Creature),
                Ability::Keyword(Changeling),
            )],
            ..Default::default()
        },
        then: None,
    }))
}
