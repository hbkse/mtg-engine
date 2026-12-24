use crate::helpers::*;
use crate::ids::ADELINE_RESPLENDENT_CATHAR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Adeline, Resplendent Cathar: Vigilance
// Adeline's power is equal to the number of creatures you control.
// Whenever you attack, for each opponent, create a 1/1 white Human creature token that's tapped and attacking that player or a planeswalker they control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADELINE_RESPLENDENT_CATHAR,
        "Adeline, Resplendent Cathar",
        "{1}{W}{W}",
        &["Human", "Knight"],
        0,
        4,
    )
    .legendary()
    .star_pt(true, false)
    .with_keywords(&[Vigilance])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(creatures_you_control()),
            toughness: mtg_engine_core::effect::Amount::Fixed(4),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::seq(vec![
                    Effect::create_tokens(token("mid", token_ids::HUMAN_1_1_WHITE), 1)
                        .tokens_tapped().named("created"),
                    // Rule 508.4: attacking the player or a planeswalker they control.
                    Effect::PutIntoCombatAttackingPlayerOrPlaneswalker {
                        what: Objects::named("created"),
                        player: PlayerRef::ThatPlayer,
                    },
                ])),
            },
        )
        .with_text("Whenever you attack, for each opponent, create a 1/1 white Human creature token that's tapped and attacking that player or a planeswalker they control."),
    )
}
