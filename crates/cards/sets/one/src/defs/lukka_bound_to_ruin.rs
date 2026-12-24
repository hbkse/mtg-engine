use crate::helpers::*;
use crate::ids::LUKKA_BOUND_TO_RUIN;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lukka, Bound to Ruin: Compleated ({R/G/P} can be paid with {R}, {G}, or 2 life. If life was paid, this planeswalker enters with two fewer loyalty counters.)
// +1: Add {R}{G}. Spend this mana only to cast creature spells or activate abilities of creatures.
// −1: Create a 3/3 green Phyrexian Beast creature token with toxic 1.
// −4: Lukka deals X damage divided as you choose among any number of target creatures and/or planeswalkers, where X is the greatest power among creatures you control as you activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        LUKKA_BOUND_TO_RUIN,
        "Lukka, Bound to Ruin",
        "{2}{R}{R/G/P}{G}",
        "Lukka",
        5,
    )
    .legendary()
    .with_ability(Ability::compleated())
    .with_ability(
        // Rule 605.1a: a loyalty ability is never a mana ability; it
        // resolves like any other.
        Ability::loyalty(
            1,
            vec![],
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![ManaType::Red, ManaType::Green]),
                // Rule 106.6.
                restriction: Some(ManaRestriction {
                    spells: Some(ObjectFilter::spell().with_type(CardType::Creature)),
                    // "Abilities of creatures": on the battlefield (rule 109.2).
                    abilities_of: Some(ObjectFilter::creature()),
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        )
        .with_text("+1: Add {R}{G}. Spend this mana only to cast creature spells or activate abilities of creatures."),
    )
    .with_ability(
        Ability::loyalty(
            -1,
            vec![],
            Effect::create_tokens(token("one", token_ids::PHYREXIAN_BEAST_3_3_GREEN), 1),
        )
        .with_text("−1: Create a 3/3 green Phyrexian Beast creature token with toxic 1."),
    )
    .with_ability(
        Ability::loyalty(
            -4,
            // Rule 601.2d: X is computed, and divided, as the targets are
            // chosen while it's activated.
            vec![
                TargetSpec::object(creature_or_planeswalker()).divided_amount(Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::creature().you_control()),
                    what: Aggregate::GreatestPower,
                }),
            ],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
        .with_text("−4: Lukka deals X damage divided as you choose among any number of target creatures and/or planeswalkers, where X is the greatest power among creatures you control as you activate this ability."),
    )
}
