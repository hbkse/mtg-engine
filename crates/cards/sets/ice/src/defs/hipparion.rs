use crate::ids::HIPPARION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Hipparion: This creature can't block creatures with power 3 or greater unless you pay {1}.
// Rule 509.1d: a cost to block, for each such attacker it blocks.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HIPPARION, "Hipparion", "{1}{W}", &["Horse"], 1, 3).with_ability(
        Ability::Static(
            StaticAbility::cost_to_block(
                ObjectFilter::attached_self(),
                ManaCost::parse("{1}").unwrap(),
            )
            .blocking(ObjectFilter::creature().min_power(3)),
        ),
    )
}
