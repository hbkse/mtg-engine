use crate::ids::CRYSTAL_DRAGON_ROB_THE_HOARD;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crystal Dragon: Flying, vigilance
// // Rob the Hoard: Return target artifact, enchantment, or legendary card from your graveyard to your hand. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRYSTAL_DRAGON_ROB_THE_HOARD,
        "Crystal Dragon",
        "{4}{W}{W}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_adventure(
        CardDefinition::sorcery(CRYSTAL_DRAGON_ROB_THE_HOARD, "Rob the Hoard", "{1}{W}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().you_own().any_of(vec![
                        ObjectFilter::card_in_graveyard()
                            .any_type(&[CardType::Artifact, CardType::Enchantment]),
                        ObjectFilter::card_in_graveyard().supertype(Supertype::Legendary),
                    ]),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
    )
}
