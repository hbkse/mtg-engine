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
    let five_untapped_lands = Condition::AmountAtLeast {
        amount: count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control()
                .tapped(false),
        ),
        n: 5,
    };
    CardDefinition::creature(DUST_ANIMUS, "Dust Animus", "{1}{W}", &["Spirit"], 2, 3)
        .with_keywords(&[Flying])
        .with_ability(Ability::Static(StaticAbility::EntersWithCountersOfKinds {
            filter: ObjectFilter::attached_self(),
            counters: vec![(CounterKind::PlusOnePlusOne, 2), (named("lifelink"), 1)],
            condition: Some(five_untapped_lands),
        }))
        .with_ability(Ability::plot("{1}{W}"))
}
