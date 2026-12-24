use crate::helpers::*;
use crate::ids::MIZZIUM_TANK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;

// Mizzium Tank: Trample
// Whenever you cast a noncreature spell, this Vehicle becomes an artifact creature and gets +1/+1 until end of turn.
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MIZZIUM_TANK, "Mizzium Tank", "{1}{R}{R}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 2)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, noncreature_spell()),
                vec![],
                Effect::seq(vec![
                    becomes_artifact_creature(Objects::This, true),
                    Effect::Continuous {
                        what: Objects::This,
                        kind: ContinuousEffectKind::ModifyPowerToughness {
                            power: 1,
                            toughness: 1,
                        },
                        until_end_of_turn: true,
                    },
                ]),
            )
            .with_text("Whenever you cast a noncreature spell, this Vehicle becomes an artifact creature and gets +1/+1 until end of turn."),
        )
        .with_ability(Ability::crew(1))
}
