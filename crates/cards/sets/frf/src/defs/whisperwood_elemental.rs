use crate::helpers::*;
use crate::ids::WHISPERWOOD_ELEMENTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Whisperwood Elemental: At the beginning of your end step, manifest the top card of your library. (Put it onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
// Sacrifice this creature: Until end of turn, face-up nontoken creatures you control gain "When this creature dies, manifest the top card of your library."
pub fn card() -> CardDefinition {
    CardDefinition::creature(WHISPERWOOD_ELEMENTAL, "Whisperwood Elemental", "{3}{G}{G}", &["Elemental"], 4, 4)
    .with_ability(
        Ability::triggered(Trigger::step_begins(Step::End, Who::You), vec![], Effect::manifest_top(1))
            .with_text("At the beginning of your end step, manifest the top card of your library."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::gain_ability(
                Objects::Matching(creatures_you_control().face_down(false).token(false)),
                Ability::triggered(Trigger::this_dies(), vec![], Effect::manifest_top(1))
                    .with_text("When this creature dies, manifest the top card of your library."),
            ),
        )
        .with_text("Sacrifice this creature: Until end of turn, face-up nontoken creatures you control gain \"When this creature dies, manifest the top card of your library.\""),
    )
}
