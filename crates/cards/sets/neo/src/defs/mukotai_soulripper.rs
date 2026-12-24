use crate::helpers::*;
use crate::ids::MUKOTAI_SOULRIPPER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Mukotai Soulripper: Whenever this Vehicle attacks, you may sacrifice another artifact or creature. If you do, put a +1/+1 counter on this Vehicle and it gains menace until end of turn.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MUKOTAI_SOULRIPPER, "Mukotai Soulripper", "{1}{B}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 3)
        .with_ability(
            Ability::when_attacks(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: artifact_or_creature().you_control().other(),
                },
                then: Some(Box::new(Effect::seq(vec![
                    plus_one_counter(Objects::This),
                    Effect::gain_keyword(Objects::This, Keyword::Menace),
                ]))),
                otherwise: None,
            })
            .with_text("Whenever this Vehicle attacks, you may sacrifice another artifact or creature. If you do, put a +1/+1 counter on this Vehicle and it gains menace until end of turn."),
        )
        .with_ability(Ability::crew(2))
}
