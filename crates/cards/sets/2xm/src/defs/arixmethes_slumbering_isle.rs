use crate::helpers::*;
use crate::ids::ARIXMETHES_SLUMBERING_ISLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Arixmethes, Slumbering Isle: Arixmethes enters tapped with five slumber counters on it.
// As long as Arixmethes has a slumber counter on it, it's a land. (It's not a creature.)
// Whenever you cast a spell, you may remove a slumber counter from Arixmethes.
// {T}: Add {G}{U}.
pub fn card() -> CardDefinition {
    let slumber = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("slumber")),
    };
    let has_slumber = || Condition::AmountAtLeast {
        amount: slumber(),
        n: 1,
    };
    CardDefinition::creature(
        ARIXMETHES_SLUMBERING_ISLE,
        "Arixmethes, Slumbering Isle",
        "{2}{G}{U}",
        &["Kraken"],
        12,
        12,
    )
    .legendary()
    .with_ability(Ability::enters_tapped())
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: named("slumber"),
        count: Amount::Fixed(5),
        condition: None,
    }))
    // Rule 205.1a: it's a land and nothing else (the ruling).
    .with_ability(self_static(
        has_slumber(),
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                set_types: Some(vec![CardType::Land]),
                ..Default::default()
            },
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell()),
            vec![],
            Effect::when(
                has_slumber(),
                Effect::Optional {
                    effect: Box::new(Effect::RemoveCounters {
                        from: Objects::This,
                        counter: named("slumber"),
                        count: Amount::Fixed(1),
                    }),
                },
            ),
        )
        .with_text("Whenever you cast a spell, you may remove a slumber counter from Arixmethes."),
    )
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::Fixed(vec![ManaType::Green, ManaType::Blue])),
    ))
}
