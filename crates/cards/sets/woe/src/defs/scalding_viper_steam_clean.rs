use crate::ids::SCALDING_VIPER_STEAM_CLEAN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scalding Viper: Whenever an opponent casts a spell with mana value 3 or less, this creature deals 1 damage to that player.
// // Steam Clean: Return target nonland permanent to its owner's hand. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCALDING_VIPER_STEAM_CLEAN,
        "Scalding Viper",
        "{1}{R}",
        &["Elemental", "Snake"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell().max_mana_value(3)),
            vec![],
            Effect::damage(1, PlayerRef::Triggering),
        )
        .with_text("Whenever an opponent casts a spell with mana value 3 or less, this creature deals 1 damage to that player."),
    )
    .with_adventure(
        CardDefinition::sorcery(SCALDING_VIPER_STEAM_CLEAN, "Steam Clean", "{1}{U}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::object(ObjectFilter::permanent().not_type(CardType::Land))],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
    )
}
