use crate::helpers::*;
use crate::ids::HARVEST_HAND_SCROUNGED_SCYTHE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Harvest Hand: When this creature dies, return it to the battlefield transformed under your control.
// // Scrounged Scythe: Equipped creature gets +1/+1.
// As long as equipped creature is a Human, it has menace. (It can't be blocked except by two or more creatures.)
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    let scythe =
        CardDefinition::equipment(HARVEST_HAND_SCROUNGED_SCYTHE, "Scrounged Scythe", "", "{2}")
            .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
            .with_ability(Ability::as_long_as(
                one_exists(ObjectFilter::attached().subtype("Human")),
                StaticAbility::GrantAbility {
                    filter: ObjectFilter::attached(),
                    ability: Box::new(Ability::Keyword(Keyword::Menace)),
                },
            ));
    CardDefinition::creature(
        HARVEST_HAND_SCROUNGED_SCYTHE,
        "Harvest Hand",
        "{3}",
        &["Scarecrow"],
        2,
        2,
    )
    .also_type(mtg_engine_core::card::CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::put_onto_battlefield_transformed(Objects::This, PlayerRef::Controller, None),
        )
        .with_text(
            "When this creature dies, return it to the battlefield transformed under your control.",
        ),
    )
    .with_back_face(scythe)
}
