use crate::ids::RESTORATION_SPECIALIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Restoration Specialist: {W}, Sacrifice this creature: Return up to one target artifact card and up to one target enchantment card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RESTORATION_SPECIALIST,
        "Restoration Specialist",
        "{1}{W}",
        &["Dwarf", "Artificer"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![crate::helpers::mana("{W}"), Cost::SacrificeThis],
            vec![
                TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Artifact),
                )
                .optional(),
                TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Enchantment),
                )
                .optional().separate_word(),
            ],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::ReturnToHand(Objects::Target(1)),
            ]),
        )
        .with_text("{W}, Sacrifice this creature: Return up to one target artifact card and up to one target enchantment card from your graveyard to your hand."),
    )
}
