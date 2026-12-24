use crate::ids::KOLAGHAN_STORMSINGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kolaghan Stormsinger: Haste
// Megamorph {R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
// When this creature is turned face up, target creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOLAGHAN_STORMSINGER,
        "Kolaghan Stormsinger",
        "{R}",
        &["Human", "Shaman"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::megamorph("{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
        )
        .with_text(
            "When this creature is turned face up, target creature gains haste until end of turn.",
        ),
    )
}
