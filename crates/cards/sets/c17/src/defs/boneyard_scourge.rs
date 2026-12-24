use crate::helpers::*;
use crate::ids::BONEYARD_SCOURGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Boneyard Scourge: Flying
// Whenever a Dragon you control dies while this card is in your graveyard, you may pay {1}{B}. If you do, return this card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BONEYARD_SCOURGE,
        "Boneyard Scourge",
        "{2}{B}{B}",
        &["Zombie", "Dragon"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 113.6k: it works from the graveyard.
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::dies(ObjectFilter::permanent().you_control().subtype("Dragon")),
            None,
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}{B}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::put_onto_battlefield(Objects::This))),
                otherwise: None,
            },
        )
        .with_text("Whenever a Dragon you control dies while this card is in your graveyard, you may pay {1}{B}. If you do, return this card from your graveyard to the battlefield."),
    )
}
