use crate::ids::ZOG_TRICERATON_CASTAWAY;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Zog, Triceraton Castaway: Reach, trample
// When Zog enters, target creature can't block this turn.
// Mountaincycling {2} ({2}, Discard this card: Search your library for a Mountain card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZOG_TRICERATON_CASTAWAY,
        "Zog, Triceraton Castaway",
        "{4}{R}",
        &["Dinosaur", "Soldier"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("When Zog enters, target creature can't block this turn."),
    )
    .with_ability(Ability::typecycling("Mountain", "{2}"))
}
