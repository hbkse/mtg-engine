use crate::ids::IMPERIOSAUR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::target::ObjectFilter;

// Imperiosaur: Spend only mana produced by basic lands to cast this spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IMPERIOSAUR, "Imperiosaur", "{2}{G}{G}", &["Dinosaur"], 5, 5)
        .with_ability(Ability::spend_only_mana_from(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .supertype(Supertype::Basic),
        ))
}
