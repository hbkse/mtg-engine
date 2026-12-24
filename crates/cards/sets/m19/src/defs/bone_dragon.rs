use crate::helpers::*;
use crate::ids::BONE_DRAGON;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Bone Dragon: Flying
// {3}{B}{B}, Exile seven other cards from your graveyard: Return this card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    // Rules 118.3 / 602.2b: seven costs, each paid with a different card.
    let mut costs = vec![mana("{3}{B}{B}")];
    costs.extend(
        (0..7).map(|_| Cost::ExileMatching(ObjectFilter::card_in_graveyard().you_own().other())),
    );
    CardDefinition::creature(
        BONE_DRAGON,
        "Bone Dragon",
        "{3}{B}{B}",
        &["Dragon", "Skeleton"],
        5,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            from_graveyard: true,
            ..ActivatedAbility::new(
                costs,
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
        .with_text("{3}{B}{B}, Exile seven other cards from your graveyard: Return this card from your graveyard to the battlefield tapped."),
    )
}
