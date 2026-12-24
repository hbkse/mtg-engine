use crate::ids::DAN_LEWIS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Dan Lewis: Noncreature, non-Equipment artifacts you control are Equipment in addition to their other types and have "Equipped creature gets +1/+0" and equip {1}.
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DAN_LEWIS, "Dan Lewis", "{1}{R}", &["Human"], 2, 2)
        .legendary()
        // Rule 613.6: what is noncreature and non-Equipment in layer 4 gets
        // the abilities too.
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .not_type(CardType::Creature)
                .not_subtype("Equipment")
                .you_control(),
            changes: CharacteristicChanges {
                add_subtypes: vec!["Equipment".into()],
                add_abilities: vec![
                    Ability::anthem(ObjectFilter::attached(), 1, 0),
                    Ability::equip("{1}"),
                ],
                ..Default::default()
            },
        }))
        .with_keywords(&[Keyword::DoctorsCompanion])
}
