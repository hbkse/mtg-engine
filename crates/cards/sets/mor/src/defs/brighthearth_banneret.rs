use crate::ids::BRIGHTHEARTH_BANNERET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Brighthearth Banneret: Elemental spells and Warrior spells you cast cost {1} less to cast.
// Reinforce 1—{1}{R} ({1}{R}, Discard this card: Put a +1/+1 counter on target creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIGHTHEARTH_BANNERET,
        "Brighthearth Banneret",
        "{1}{R}",
        &["Elemental", "Warrior"],
        1,
        1,
    )
    // One list: a spell that's both costs {1} less, not {2}.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell()
            .subtype("Elemental")
            .subtype("Warrior"),
        amount: 1,
        per: None,
    }))
    .with_ability(Ability::reinforce(Amount::Fixed(1), "{1}{R}"))
}
