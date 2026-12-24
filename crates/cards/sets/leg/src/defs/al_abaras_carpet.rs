use crate::helpers::*;
use crate::ids::AL_ABARAS_CARPET;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Al-abara's Carpet: {5}, {T}: Prevent all damage that would be dealt to you this turn by attacking creatures without flying.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(AL_ABARAS_CARPET, "Al-abara's Carpet", "{5}").with_ability(
        Ability::activated(
            vec![mana("{5}"), Cost::Tap],
            vec![],
            DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                .from_sources(
                    ObjectFilter::creature()
                        .attacking()
                        .without_keyword(Keyword::Flying),
                )
                .effect(),
        )
        .with_text("{5}, {T}: Prevent all damage that would be dealt to you this turn by attacking creatures without flying."),
    )
}
