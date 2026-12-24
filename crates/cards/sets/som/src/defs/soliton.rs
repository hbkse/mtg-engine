use crate::helpers::*;
use crate::ids::SOLITON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Soliton: {U}: Untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOLITON, "Soliton", "{5}", &["Construct"], 3, 4)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(vec![mana("{U}")], vec![], Effect::Untap(Objects::This))
                .with_text("{U}: Untap this creature."),
        )
}
