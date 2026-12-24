use crate::helpers::*;
use crate::ids::GISA_THE_HELLRAISER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Menace, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Gisa, the Hellraiser: Ward—{2}, Pay 2 life.
// Skeletons and Zombies you control get +1/+1 and have menace.
// Whenever you commit a crime, create two tapped 2/2 blue and black Zombie Rogue creature tokens. This ability triggers only once each turn. (Targeting opponents, anything they control, and/or cards in their graveyards is a crime.)
pub fn card() -> CardDefinition {
    let skeletons_and_zombies = || {
        ObjectFilter::permanent()
            .with(Predicate::Subtype(strings(&["Skeleton", "Zombie"])))
            .you_control()
    };
    CardDefinition::creature(
        GISA_THE_HELLRAISER,
        "Gisa, the Hellraiser",
        "{3}{B}{B}",
        &["Human", "Warlock"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::ward_with(
        ResolutionCost::Mana {
            mana: cost("{2}"),
            life: 2,
        },
        "{2}, Pay 2 life.",
    ))
    .with_ability(Ability::anthem(skeletons_and_zombies(), 1, 1))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: skeletons_and_zombies(),
        ability: Box::new(Ability::Keyword(Menace)),
    }))
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::commits_crime(Who::You),
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("otj", token_ids::ZOMBIE_ROGUE)),
                count: Amount::Fixed(2),
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("Whenever you commit a crime, create two tapped 2/2 blue and black Zombie Rogue creature tokens. This ability triggers only once each turn."),
    )
}
