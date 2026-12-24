use crate::helpers::*;
use crate::ids::ASHNOD_FLESH_MECHANIST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Ashnod, Flesh Mechanist: Deathtouch
// Whenever Ashnod attacks, you may sacrifice another creature. If you do, create a tapped Powerstone token.
// {5}, Exile a creature card from your graveyard: Create a tapped 3/3 colorless Zombie artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASHNOD_FLESH_MECHANIST,
        "Ashnod, Flesh Mechanist",
        "{B}",
        &["Human", "Artificer"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: creatures_you_control().other(),
            },
            then: Some(Box::new(create_powerstones(1))),
            otherwise: None,
        })
        .with_text("Whenever Ashnod attacks, you may sacrifice another creature. If you do, create a tapped Powerstone token."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{5}"),
                Cost::ExileMatching(creature_card_in_your_graveyard()),
            ],
            vec![],
            Effect::create_tokens(token("bro", token_ids::ZOMBIE_3_3_COLORLESS), 1).tapped(),
        )
        .with_text("{5}, Exile a creature card from your graveyard: Create a tapped 3/3 colorless Zombie artifact creature token."),
    )
}
