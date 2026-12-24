use crate::helpers::*;
use crate::ids::CALLOUS_OPPRESSOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Callous Oppressor: You may choose not to untap this creature during your untap step.
// As this creature enters, an opponent chooses a creature type.
// {T}: Gain control of target creature that isn't of the chosen type for as long as this creature remains tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CALLOUS_OPPRESSOR,
        "Callous Oppressor",
        "{1}{U}{U}",
        &["Octopus"],
        1,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
    .with_ability(Ability::as_enters_opponent_chooses(
        EnterChoiceKind::CreatureType,
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().except(
                ObjectFilter::in_zone(FilterZone::Any).chosen_type(),
            ))],
            Effect::ForAsLongAs {
                condition: for_as_long_as_this_is_tapped(),
                effect: Box::new(Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("{T}: Gain control of target creature that isn't of the chosen type for as long as this creature remains tapped."),
    )
}
