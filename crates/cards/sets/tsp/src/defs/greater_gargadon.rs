use crate::ids::GREATER_GARGADON;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Greater Gargadon: Suspend 10—{R} (Rather than cast this card from your hand, you may pay {R} and exile it with ten time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
// Sacrifice an artifact, creature, or land: Remove a time counter from this card. Activate only if this card is suspended.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREATER_GARGADON,
        "Greater Gargadon",
        "{9}{R}",
        &["Beast"],
        9,
        7,
    )
    .suspend(10, "{R}")
    .with_ability(
        Ability::Activated(ActivatedAbility {
            from_exile: true,
            condition: Some(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::suspended(),
            }),
            ..ActivatedAbility::new(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .with_type(CardType::Creature)
                        .with_type(CardType::Land),
                )],
                vec![],
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: CounterKind::time(),
                    count: Amount::Fixed(1),
                },
            )
        })
        .with_text("Sacrifice an artifact, creature, or land: Remove a time counter from this card. Activate only if this card is suspended."),
    )
}
