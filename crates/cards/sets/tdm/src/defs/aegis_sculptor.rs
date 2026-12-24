use crate::helpers::*;
use crate::ids::AEGIS_SCULPTOR;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Aegis Sculptor: Flying
// Ward {2}
// At the beginning of your upkeep, you may exile two cards from your graveyard. If you do, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AEGIS_SCULPTOR,
        "Aegis Sculptor",
        "{3}{U}",
        &["Bird", "Wizard"],
        2,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::ManaAndExileFromGraveyard {
                    mana: cost(""),
                    count: 2,
                },
                then: Some(Box::new(plus_one_counter(Objects::This))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your upkeep, you may exile two cards from your graveyard. If you do, put a +1/+1 counter on this creature."),
    )
}
