use crate::helpers::*;
use crate::ids::MIRRI_THE_CURSED;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Mirri the Cursed: Flying, first strike, haste
// Whenever Mirri deals combat damage to a creature, put a +1/+1 counter on Mirri.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIRRI_THE_CURSED,
        "Mirri the Cursed",
        "{2}{B}{B}",
        &["Vampire", "Cat"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::FirstStrike, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Creature,
            ),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text(
            "Whenever Mirri deals combat damage to a creature, put a +1/+1 counter on Mirri.",
        ),
    )
}
