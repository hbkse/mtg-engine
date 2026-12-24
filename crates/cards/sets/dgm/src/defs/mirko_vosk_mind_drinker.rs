use crate::ids::MIRKO_VOSK_MIND_DRINKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Mirko Vosk, Mind Drinker: Flying
// Whenever Mirko Vosk deals combat damage to a player, that player reveals cards from the top of their library until they reveal four land cards, then puts those cards into their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIRKO_VOSK_MIND_DRINKER, "Mirko Vosk, Mind Drinker", "{3}{U}{B}", &["Vampire"], 2, 4).legendary().with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::RevealUntil {
                    player: PlayerRef::Triggering,
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    destination: CardDestination::Graveyard,
                    rest: RestDestination::Graveyard,
                    count: Some(Amount::Fixed(4)),
                    choose: None,
                },
            )
            .with_text("Whenever Mirko Vosk deals combat damage to a player, that player reveals cards from the top of their library until they reveal four land cards, then puts those cards into their graveyard."),
        )
}
