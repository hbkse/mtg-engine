use crate::helpers::*;
use crate::ids::DUST_ANIMUS;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Dust Animus: Flying
// If you control five or more untapped lands, this creature enters with two +1/+1 counters and a lifelink counter on it.
// Plot {1}{W} (You may pay {1}{W} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    // Rule 614.1c: one condition for both counters.
    let five_untapped_lands = || {
        Some(Condition::AmountAtLeast {
            amount: count(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control()
                    .tapped(false),
            ),
            n: 5,
        })
    };
    CardDefinition::creature(DUST_ANIMUS, "Dust Animus", "{1}{W}", &["Spirit"], 2, 3)
        .with_keywords(&[Flying])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(2),
            condition: five_untapped_lands(),
        }))
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("lifelink"),
            count: Amount::Fixed(1),
            condition: five_untapped_lands(),
        }))
        .with_ability(Ability::plot("{1}{W}"))
}
