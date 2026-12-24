use crate::helpers::*;
use crate::ids::TEACHERS_PEST;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Teacher's Pest: Menace (This creature can't be blocked except by two or more creatures.)
// Whenever this creature attacks, you gain 1 life.
// {B}{G}: Return this card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEACHERS_PEST,
        "Teacher's Pest",
        "{B}{G}",
        &["Skeleton", "Pest"],
        1,
        1,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::when_attacks(Effect::gain_life(1))
            .with_text("Whenever this creature attacks, you gain 1 life."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            from_graveyard: true,
            ..ActivatedAbility::new(
                vec![mana("{B}{G}")],
                vec![],
                Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                },
            )
        })
        .with_text("{B}{G}: Return this card from your graveyard to the battlefield tapped."),
    )
}
