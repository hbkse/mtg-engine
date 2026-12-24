use crate::helpers::*;
use crate::ids::ANCIENT_CELLARSPAWN;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ancient Cellarspawn: Each spell you cast that's a Demon, Horror, or Nightmare costs {1} less to cast.
// Whenever you cast a spell, if the amount of mana spent to cast it was less than its mana value, target opponent loses life equal to the difference.
pub fn card() -> CardDefinition {
    // Rules 603.4 / 608.2h: the spell's mana value as it is, or as it last
    // existed on the stack.
    let difference = || {
        Amount::Minus(
            Box::new(that_spells_mana_value()),
            Box::new(mana_spent_on(Objects::Triggering)),
        )
    };
    CardDefinition::creature(
        ANCIENT_CELLARSPAWN,
        "Ancient Cellarspawn",
        "{1}{B}{B}",
        &["Horror"],
        3,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell()
            .subtype("Demon")
            .subtype("Horror")
            .subtype("Nightmare"),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::triggered_if(
            Trigger::you_cast(ObjectFilter::spell()),
            Condition::AmountAtLeast {
                amount: difference(),
                n: 1,
            },
            vec![TargetSpec::opponent()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: difference(),
            },
        )
        .with_text("Whenever you cast a spell, if the amount of mana spent to cast it was less than its mana value, target opponent loses life equal to the difference."),
    )
}
