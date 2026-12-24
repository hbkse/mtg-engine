use crate::helpers::*;
use crate::ids::CRUEL_SOMNOPHAGE_CANT_WAKE_UP;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cruel Somnophage: Cruel Somnophage's power and toughness are each equal to the number of creature cards in all graveyards.
// // Can't Wake Up: Target player mills four cards. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    let creature_cards = || {
        count(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Creature)
                .for_any_player(),
        )
    };
    CardDefinition::creature(
        CRUEL_SOMNOPHAGE_CANT_WAKE_UP,
        "Cruel Somnophage",
        "{1}{B}",
        &["Nightmare"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: creature_cards(),
            toughness: creature_cards(),
        },
    ))
    .with_adventure(
        CardDefinition::sorcery(CRUEL_SOMNOPHAGE_CANT_WAKE_UP, "Can't Wake Up", "{1}{U}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(4),
                },
            ),
    )
}
