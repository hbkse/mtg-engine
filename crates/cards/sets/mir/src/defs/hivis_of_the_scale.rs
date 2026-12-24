use crate::ids::HIVIS_OF_THE_SCALE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hivis of the Scale: You may choose not to untap Hivis during your untap step.
// {T}: Gain control of target Dragon for as long as you control Hivis and Hivis remains tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIVIS_OF_THE_SCALE,
        "Hivis of the Scale",
        "{3}{R}{R}",
        &["Lizard", "Shaman"],
        3,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Dragon"),
            )],
            Effect::ForAsLongAs {
                condition: ForAsLongAs::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::permanent().you_control().tapped(true),
                },
                effect: Box::new(Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("{T}: Gain control of target Dragon for as long as you control Hivis and Hivis remains tapped."),
    )
}
