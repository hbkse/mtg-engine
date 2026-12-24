use crate::ids::CLOUDSTEEL_KIRIN;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Cloudsteel Kirin: Flying
// Equipped creature has flying and "You can't lose the game and your opponents can't win the game."
// Reconfigure {5} ({5}: Attach to target creature you control; or unattach from a creature. Reconfigure only as a sorcery. While attached, this isn't a creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOUDSTEEL_KIRIN,
        "Cloudsteel Kirin",
        "{2}{W}",
        &["Equipment", "Kirin"],
        3,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Flying])
    .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::Static(StaticAbility::cant_lose_nor_opponents_win())),
    }))
    .with_reconfigure("{5}")
}
