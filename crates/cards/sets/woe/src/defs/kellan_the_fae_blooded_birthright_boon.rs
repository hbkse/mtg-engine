use crate::helpers::*;
use crate::ids::KELLAN_THE_FAE_BLOODED_BIRTHRIGHT_BOON;
use mtg_engine_core::ability::Keyword::DoubleStrike;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Kellan, the Fae-Blooded: Double strike
// Other creatures you control get +1/+0 for each Aura and Equipment attached to Kellan.
// // Birthright Boon: Search your library for an Aura or Equipment card, reveal it, put it into your hand, then shuffle. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KELLAN_THE_FAE_BLOODED_BIRTHRIGHT_BOON,
        "Kellan, the Fae-Blooded",
        "{2}{R}",
        &["Human", "Faerie"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[DoubleStrike])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: creatures_you_control().other(),
        power: count(
            ObjectFilter::permanent()
                .any_of(vec![
                    ObjectFilter::permanent().subtype("Aura"),
                    ObjectFilter::permanent().subtype("Equipment"),
                ])
                .attached_to_this(),
        ),
        toughness: Amount::Fixed(0),
    }))
    .with_adventure(
        CardDefinition::sorcery(
            KELLAN_THE_FAE_BLOODED_BIRTHRIGHT_BOON,
            "Birthright Boon",
            "{1}{W}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().any_of(vec![
                    ObjectFilter::card_in_library().subtype("Aura"),
                    ObjectFilter::card_in_library().subtype("Equipment"),
                ]),
                1,
                CardDestination::Hand,
            ),
        ),
    )
}
