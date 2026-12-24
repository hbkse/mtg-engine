use crate::helpers::*;
use crate::ids::ELEPHANT_RESURGENCE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Elephant Resurgence: Each player creates a green Elephant creature token. Those creatures have "This token's power and toughness are each equal to the number of creature cards in its controller's graveyard."
pub fn card() -> CardDefinition {
    let creature_cards = || {
        count(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Creature),
        )
    };
    // No Scryfall token set prints it. "Its controller's graveyard": whoever
    // controls the token now (604.3).
    let elephant = CardDefinition::creature_token("Elephant", &[Color::Green], &["Elephant"], 0, 0)
        .star_pt(true, true)
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: creature_cards(),
                toughness: creature_cards(),
            },
        ));
    CardDefinition::sorcery(ELEPHANT_RESURGENCE, "Elephant Resurgence", "{1}{G}").spell(
        vec![],
        Effect::create_tokens_for(PlayerRef::EachPlayer, elephant, Amount::Fixed(1)),
    )
}
