use crate::helpers::*;
use crate::ids::ZINNIA_VALLEYS_VOICE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Zinnia, Valley's Voice: Flying
// Zinnia gets +X/+0, where X is the number of other creatures you control with base power 1.
// Creature spells you cast gain offspring {2} as you cast them. (You may pay an additional {2} as you cast a creature spell. If you do, when that creature enters, create a 1/1 token copy of it.)
pub fn card() -> CardDefinition {
    // Rule 208.4b: after effects that set it, before those that modify it.
    let base_power = || Amount::Quantity {
        of: Objects::Affected,
        what: Quantity::BasePower,
    };
    CardDefinition::creature(
        ZINNIA_VALLEYS_VOICE,
        "Zinnia, Valley's Voice",
        "{U}{R}{W}",
        &["Bird", "Bard"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(
            creatures_you_control()
                .other()
                .amount_for_it_at_least(base_power(), 1)
                .except(ObjectFilter::creature().amount_for_it_at_least(base_power(), 2)),
        ),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell().with_type(CardType::Creature),
        ability: Box::new(Ability::Offspring(
            ManaCost::parse("{2}").expect("a mana cost"),
        )),
    }))
}
