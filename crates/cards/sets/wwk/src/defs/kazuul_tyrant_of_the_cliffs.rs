use crate::helpers::*;
use crate::ids::KAZUUL_TYRANT_OF_THE_CLIFFS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kazuul, Tyrant of the Cliffs: Whenever a creature an opponent controls attacks, if you're the defending player, create a 3/3 red Ogre creature token unless that creature's controller pays {3}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAZUUL_TYRANT_OF_THE_CLIFFS,
        "Kazuul, Tyrant of the Cliffs",
        "{3}{R}{R}",
        &["Ogre", "Warrior"],
        5,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attacks(
                ObjectFilter::creature()
                    .opponent_controls()
                    .attacking_you_or_your_planeswalker(),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOf(That::Triggering),
                cost: ResolutionCost::Mana {
                    mana: cost("{3}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::create_tokens(
                    token("wwk", crate::token_ids::OGRE_3_3_RED),
                    1,
                ))),
            },
        )
        .with_text("Whenever a creature an opponent controls attacks, if you're the defending player, create a 3/3 red Ogre creature token unless that creature's controller pays {3}."),
    )
}
