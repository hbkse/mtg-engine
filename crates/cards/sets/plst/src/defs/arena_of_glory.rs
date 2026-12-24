use crate::helpers::*;
use crate::ids::ARENA_OF_GLORY;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaRider;
use mtg_engine_core::mana::ManaType::Red;
use mtg_engine_core::target::ObjectFilter;

// Arena of Glory: This land enters tapped unless you control a Mountain.
// {T}: Add {R}.
// {R}, {T}, Exert this land: Add {R}{R}. If any of that mana is spent on a creature spell, it gains haste until end of turn. (An exerted permanent won't untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::land(ARENA_OF_GLORY, "Arena of Glory")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent().subtype("Mountain"),
        )))
        .with_ability(Ability::tap_for_mana(Red))
        .with_ability(
            // Rule 701.43a: exerting is part of the cost of this mana ability.
            // Rule 106.6: the rider applies to the spell the mana is spent on.
            mana_ability(
                vec![mana("{R}"), Cost::Tap, Cost::ExertThis],
                Effect::ProduceMana {
                    mana: ManaProduce::Fixed(vec![Red, Red]),
                    restriction: None,
                    rider: Some(ManaRider::SpellGainsKeyword {
                        spells: ObjectFilter::spell().with_type(CardType::Creature),
                        keyword: Keyword::Haste,
                        lasts: false,
                    }),
                    persistent: false,
                },
            ),
        )
}
