use crate::helpers::*;
use crate::ids::AVEN_LIBERATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aven Liberator: Flying
// Morph {3}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, target creature you control gains protection from the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_LIBERATOR,
        "Aven Liberator",
        "{2}{W}{W}",
        &["Bird", "Soldier"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::morph("{3}{W}"))
    .with_ability(when_turned_face_up(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::ChooseColor,
            Effect::gain_ability(
                Objects::Target(0),
                Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
            ),
        ]),
        "When this creature is turned face up, target creature you control gains protection from the color of your choice until end of turn.",
    ))
}
