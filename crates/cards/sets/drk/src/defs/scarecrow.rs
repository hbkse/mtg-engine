use crate::helpers::*;
use crate::ids::SCARECROW;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageShield, DamageTo, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Scarecrow: {6}, {T}: Prevent all damage that would be dealt to you this turn by creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCARECROW, "Scarecrow", "{5}", &["Scarecrow"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{6}"), Cost::Tap],
                vec![],
                DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                    .from_sources(ObjectFilter::creature().with_keyword(Keyword::Flying))
                    .effect(),
            )
            .with_text("{6}, {T}: Prevent all damage that would be dealt to you this turn by creatures with flying."),
        )
}
