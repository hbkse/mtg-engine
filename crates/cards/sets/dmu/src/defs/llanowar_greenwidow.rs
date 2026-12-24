use crate::helpers::*;
use crate::ids::LLANOWAR_GREENWIDOW;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Llanowar Greenwidow: Reach, trample
// Domain — {7}{G}: Return this card from your graveyard to the battlefield tapped. It gains "If this permanent would leave the battlefield, exile it instead of putting it anywhere else." This ability costs {1} less to activate for each basic land type among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LLANOWAR_GREENWIDOW,
        "Llanowar Greenwidow",
        "{2}{G}",
        &["Spider"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Reach, Keyword::Trample])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            from_graveyard: true,
            costs_less: Some(domain()),
            ..ActivatedAbility::new(
                vec![mana("{7}{G}")],
                vec![],
                Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::This,
                        owner_controls: false,
                        tapped: true,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    }
                    .named("entered"),
                    Effect::exile_instead_of_leaving(Objects::named("entered")),
                ]),
            )
        })
        .with_text("Domain — {7}{G}: Return this card from your graveyard to the battlefield tapped. It gains \"If this permanent would leave the battlefield, exile it instead of putting it anywhere else.\" This ability costs {1} less to activate for each basic land type among lands you control."),
    )
}
