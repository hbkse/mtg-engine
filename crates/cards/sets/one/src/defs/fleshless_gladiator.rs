use crate::helpers::*;
use crate::ids::FLESHLESS_GLADIATOR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Fleshless Gladiator: Corrupted — {2}{B}: Return this card from your graveyard to the battlefield tapped. You lose 1 life. Activate only if an opponent has three or more poison counters.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLESHLESS_GLADIATOR,
        "Fleshless Gladiator",
        "{1}{B}",
        &["Phyrexian", "Skeleton"],
        2,
        2,
    )
    .with_ability(
        activated(
            vec![mana("{2}{B}")],
            vec![],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                },
                lose(1, PlayerRef::Controller),
            ]),
            false,
            true,
            Some(corrupted()),
        )
        .with_text("Corrupted — {2}{B}: Return this card from your graveyard to the battlefield tapped. You lose 1 life. Activate only if an opponent has three or more poison counters."),
    )
}
