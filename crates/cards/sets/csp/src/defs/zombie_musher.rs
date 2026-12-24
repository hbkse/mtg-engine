use crate::helpers::*;
use crate::ids::ZOMBIE_MUSHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Zombie Musher: Snow landwalk (This creature can't be blocked as long as defending player controls a snow land.)
// {S}: Regenerate this creature. ({S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZOMBIE_MUSHER, "Zombie Musher", "{3}{B}", &["Zombie"], 2, 3)
        .with_supertype(Supertype::Snow)
        // Rules 702.14a / 702.14c.
        .with_ability(Ability::landwalk(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .supertype(Supertype::Snow),
        ))
        .with_ability(
            Ability::activated(vec![mana("{S}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{S}: Regenerate this creature."),
        )
}
