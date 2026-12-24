use crate::ids::VENOM_SLIVER;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Venom Sliver: Sliver creatures you control have deathtouch. (Any amount of damage a creature with deathtouch deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(VENOM_SLIVER, "Venom Sliver", "{1}{G}", &["Sliver"], 1, 1)
        .with_ability(Ability::grant(
            ObjectFilter::creature().subtype("Sliver").you_control(),
            Deathtouch,
        ))
}
