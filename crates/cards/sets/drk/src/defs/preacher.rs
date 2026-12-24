use crate::ids::PREACHER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Preacher: You may choose not to untap this creature during your untap step.
// {T}: For as long as this creature remains tapped, gain control of target creature of an opponent's choice they control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PREACHER,
        "Preacher",
        "{1}{W}{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![
                TargetSpec::object(ObjectFilter::creature().opponent_controls())
                    .of_an_opponents_choice(),
            ],
            Effect::ForAsLongAs {
                condition: ForAsLongAs::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::permanent().tapped(true),
                },
                effect: Box::new(Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("{T}: For as long as this creature remains tapped, gain control of target creature of an opponent's choice they control."),
    )
}
