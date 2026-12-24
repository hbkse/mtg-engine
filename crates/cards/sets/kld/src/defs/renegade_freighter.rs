use crate::ids::RENEGADE_FREIGHTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Renegade Freighter: Whenever this Vehicle attacks, it gets +1/+1 and gains trample until end of turn.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RENEGADE_FREIGHTER, "Renegade Freighter", "{3}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    Effect::pump_self(1, 1),
                    Effect::gain_keyword(Objects::This, Keyword::Trample),
                ]),
            )
            .with_text(
                "Whenever this Vehicle attacks, it gets +1/+1 and gains trample until end of turn.",
            ),
        )
        .with_ability(Ability::crew(2))
}
