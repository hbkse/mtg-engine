use crate::helpers::*;
use crate::ids::KILL_ZONE_ACROBAT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Kill-Zone Acrobat: Whenever this creature attacks, you may sacrifice another creature or artifact. If you do, this creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KILL_ZONE_ACROBAT,
        "Kill-Zone Acrobat",
        "{2}{B}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .with_ability(
        Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: artifact_or_creature().you_control().other(),
            },
            then: Some(Box::new(Effect::gain_keyword(
                Objects::This,
                Keyword::Flying,
            ))),
            otherwise: None,
        })
        .with_text("Whenever this creature attacks, you may sacrifice another creature or artifact. If you do, this creature gains flying until end of turn."),
    )
}
