use crate::helpers::*;
use crate::ids::NETHER_TRAITOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nether Traitor: Haste
// Shadow (This creature can block or be blocked by only creatures with shadow.)
// Whenever another creature is put into your graveyard from the battlefield, you may pay {B}. If you do, return this card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NETHER_TRAITOR, "Nether Traitor", "{B}{B}", &["Spirit"], 1, 1)
        .with_keywords(&[Keyword::Haste, Keyword::Shadow])
        .with_ability(
            // Rule 113.6k: it works from the graveyard, so its own death
            // (or one at the same time as another creature's) doesn't trigger it.
            Ability::triggered_from_graveyard(
                Trigger::dies(ObjectFilter::creature().you_own()),
                None,
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{B}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::put_onto_battlefield(Objects::This))),
                    otherwise: None,
                },
            )
            .with_text("Whenever another creature is put into your graveyard from the battlefield, you may pay {B}. If you do, return this card from your graveyard to the battlefield."),
        )
}
