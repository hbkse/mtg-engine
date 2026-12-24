use crate::helpers::*;
use crate::ids::INDOMITABLE_ARCHANGEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Indomitable Archangel: Flying
// Metalcraft — Artifacts you control have shroud as long as you control three or more artifacts. (An artifact with shroud can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INDOMITABLE_ARCHANGEL,
        "Indomitable Archangel",
        "{2}{W}{W}",
        &["Angel"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(self_static(
        metalcraft(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
            ability: Box::new(Ability::Keyword(Keyword::Shroud)),
        },
    ))
}
