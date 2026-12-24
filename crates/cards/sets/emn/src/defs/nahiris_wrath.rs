use crate::helpers::*;
use crate::ids::NAHIRIS_WRATH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Nahiri's Wrath: As an additional cost to cast this spell, discard X cards.
// Nahiri's Wrath deals damage equal to the total mana value of the discarded cards to each of up to X target creatures and/or planeswalkers.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NAHIRIS_WRATH, "Nahiri's Wrath", "{2}{R}")
        // Rules 107.3a / 601.2b / 701.9a: X announced as it's cast.
        .with_ability(Ability::AdditionalCost(Cost::DiscardX))
        .spell(
            vec![TargetSpec::object(creature_or_planeswalker()).up_to_x()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Aggregate {
                    over: Objects::PaidForCost,
                    what: Aggregate::TotalManaValue,
                },
            },
        )
}
