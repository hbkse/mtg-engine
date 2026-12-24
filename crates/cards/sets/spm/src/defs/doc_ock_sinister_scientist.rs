use crate::helpers::*;
use crate::ids::DOC_OCK_SINISTER_SCIENTIST;
use mtg_engine_core::ability::{Ability, Keyword::Hexproof, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Condition};
use mtg_engine_core::target::ObjectFilter;

// Doc Ock, Sinister Scientist: As long as there are eight or more cards in your graveyard, Doc Ock has base power and toughness 8/8.
// As long as you control another Villain, Doc Ock has hexproof. (He can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOC_OCK_SINISTER_SCIENTIST,
        "Doc Ock, Sinister Scientist",
        "{4}{U}",
        &["Human", "Scientist", "Villain"],
        4,
        5,
    )
    .legendary()
    .with_ability(self_static(
        Condition::AmountAtLeast {
            amount: count(ObjectFilter::card_in_graveyard().you_control()),
            n: 8,
        },
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                set_base_pt: Some((8, 8)),
                ..Default::default()
            },
        },
    ))
    .with_ability(self_static(
        control_at_least(ObjectFilter::permanent().subtype("Villain").other(), 1),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Hexproof)),
        },
    ))
}
