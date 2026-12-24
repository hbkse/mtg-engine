use crate::helpers::*;
use crate::ids::CRYPTWAILING;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cryptwailing: {1}, Exile two creature cards from your graveyard: Target player discards a card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CRYPTWAILING, "Cryptwailing", "{3}{B}").with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            text: Some("{1}, Exile two creature cards from your graveyard: Target player discards a card. Activate only as a sorcery.".into()),
            ..ActivatedAbility::new(
                vec![
                    mana("{1}"),
                    Cost::exile_cards(
                        ObjectFilter::card_in_graveyard().you_own().with_type(CardType::Creature),
                        2,
                    ),
                ],
                vec![TargetSpec::player()],
                Effect::Discard {
                    player: PlayerRef::Target(0),
                    count: Some(Amount::Fixed(1)),
                },
            )
        }),
    )
}
