use crate::helpers::*;
use crate::ids::EERIE_SOULTENDER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Eerie Soultender: When this creature enters, mill three cards. (Put the top three cards of your library into your graveyard.)
// {4}{B}, Exile this card from your graveyard: Return another target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EERIE_SOULTENDER,
        "Eerie Soultender",
        "{2}{B}",
        &["Spirit", "Cleric"],
        3,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(3),
        })
        .with_text("When this creature enters, mill three cards."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            from_graveyard: true,
            ..ActivatedAbility::new(
                vec![mana("{4}{B}"), Cost::ExileThis],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Creature)
                        .other(),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
        })
        .with_text("{4}{B}, Exile this card from your graveyard: Return another target creature card from your graveyard to your hand."),
    )
}
